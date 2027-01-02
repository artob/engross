# Load environment variables from `.env`, without overriding existing ones,
# and remember their names (but not their values) for `rake env:names`:
ENV_FILE = File.join(__dir__, '.env')
ENV_KEYS = []
File.readlines(ENV_FILE, chomp: true).each do |line|
  next unless line =~ /\A\s*(?:export\s+)?([A-Za-z_]\w*)=(.*)\z/
  key, value = $1, $2.strip
  value = value =~ /\A(["'])(.*)\1\z/ ? $2 : value.sub(/\s+#.*\z/, '')
  ENV_KEYS << key unless ENV_KEYS.include?(key)
  ENV[key] ||= value
end if File.exist?(ENV_FILE)

namespace :env do
  desc 'List the variable names (not values) defined in .env'
  task :names do
    abort '.env not found.' unless File.exist?(ENV_FILE)
    puts ENV_KEYS
  end
end

# What `README.md` shows, which `make README.md` renders with Readmer from
# `.config/readmer/`: transcripts of `engross`, on the example draft in
# `etc/examples/`, and a picture of the draft beside the page that engross
# signs of it. They run the `engross` and `typst` on the PATH, or the ones
# that `ENGROSS` and `TYPST` name.
require 'open3'
require 'shellwords'

ENGROSS = ENV.fetch('ENGROSS', 'engross')
TYPST = ENV.fetch('TYPST', 'typst')
EXAMPLES = File.join(__dir__, 'etc/examples')
SESSIONS = {
  'engross' => ['engross'],
  'engross-draft' => ['cat agreement.md'],
  'engross-check' => ['engross --check agreement.md'],
  'engross-fill' => ['cat values.yaml', 'engross --fill values.yaml agreement.md'],
  'engross-sign' => ['engross --fill values.yaml --sign "Ada Lovelace" ' \
                     '--date 2026-12-10 agreement.md -o signed.pdf'],
}

# Returns a transcript of commands, as they run in `etc/examples/`, without
# the variables that give engross's options. Readmer reads `{{` as Liquid,
# so a transcript with one is kept raw.
def transcript(commands)
  env = ENV.keys.grep(/\AENGROSS_/).to_h { |key| [key, nil] }
  text = commands.map do |command|
    line = command.sub(/\Aengross\b/, Shellwords.escape(ENGROSS))
    output, = Open3.capture2e(env, line, chdir: EXAMPLES)
    "$ #{command}\n#{output}"
  end.join
  text.include?('{{') ? "{% raw %}#{text}{%- endraw %}\n" : text
end

desc 'Generate what README.md shows: transcripts, and pictures'
task codegen: %w[codegen:sessions codegen:picture codegen:hero]

namespace :codegen do
  desc 'Generate the transcripts in .config/readmer/*.sh-session'
  task :sessions do
    SESSIONS.each do |name, commands|
      File.write(".config/readmer/#{name}.sh-session", transcript(commands))
    end
  end

  desc 'Generate etc/examples/signed.png, with pdftoppm (Poppler)'
  task picture: :sessions do
    Dir.chdir(EXAMPLES) do
      sh 'pdftoppm', '-png', '-r', '150', '-f', '1', '-singlefile',
         'signed.pdf', 'signed'
    end
  end

  # With only Typst's own fonts and engross's, so that it's the same
  # everywhere.
  desc 'Generate .config/readmer/hero.png, with Typst'
  task hero: :picture do
    sh TYPST, 'compile', '--ignore-system-fonts',
       '--font-path', 'etc/assets/fonts', '--root', '.',
       '--format', 'png', '--ppi', '144',
       '.config/readmer/hero.typ', '.config/readmer/hero.png'
  end
end

# Publishes the agent skill on ClawHub, with the `clawhub` CLI (or the one
# that `CLAWHUB` names), logged in with `clawhub login`. It publishes the
# version in `Cargo.toml`, once that version is tagged and the tag pushed,
# from the tag's commit. It passes what a publish otherwise leaves out: the
# categories and topics, as they're set on ClawHub, and the skill's GitHub
# source, which the CLI doesn't detect for a skill. `DRY_RUN=1` only
# previews it.
CLAWHUB = ENV.fetch('CLAWHUB', 'clawhub')
SKILL = 'skills/engross'

namespace :publish do
  desc 'Publish the agent skill on ClawHub, at the version in Cargo.toml'
  task :clawhub do
    version = File.read('Cargo.toml')[/^version = "(.+)"$/, 1]
    commit, status = Open3.capture2('git', 'rev-parse', '--verify', '--quiet',
                                    "refs/tags/#{version}^{commit}")
    abort "#{version} isn't tagged." unless status.success?
    commit = commit.strip
    _, status = Open3.capture2('git', 'ls-remote', '--exit-code', '--tags',
                               'origin', "refs/tags/#{version}")
    abort "#{version} isn't pushed." unless status.success?
    _, status = Open3.capture2('git', 'diff', '--quiet', commit, '--', SKILL)
    untracked, = Open3.capture2('git', 'ls-files', '--others',
                                '--exclude-standard', '--', SKILL)
    unless status.success? && untracked.empty?
      abort "#{SKILL} differs from what #{version} tagged."
    end
    args = [CLAWHUB, 'skill', 'publish', SKILL,
            '--version', version,
            '--categories', 'knowledge,productivity',
            '--topics', 'legal,contracts,pdf,markdown,typst',
            '--source-repo', 'artob/engross', '--source-commit', commit,
            '--source-ref', version, '--source-path', SKILL]
    args << '--dry-run' if ENV['DRY_RUN']
    sh(*args)
  end
end
