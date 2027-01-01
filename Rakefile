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
# `etc/examples/`, and a picture of the example as engross signs it. They
# run the `engross` on the PATH, or the one that `ENGROSS` names.
require 'open3'
require 'shellwords'

ENGROSS = ENV.fetch('ENGROSS', 'engross')
EXAMPLES = File.join(__dir__, 'etc/examples')
SESSIONS = {
  'engross' => ['engross'],
  'engross-draft' => ['cat agreement.md'],
  'engross-check' => ['engross --check agreement.md'],
  'engross-fill' => ['cat values.yaml', 'engross --fill values.yaml agreement.md'],
  'engross-sign' => ['engross --fill values.yaml --sign "Ada Lovelace" ' \
                     '--date 2027-01-05 agreement.md -o signed.pdf'],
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

desc 'Generate what README.md shows: transcripts, and a picture'
task codegen: %w[codegen:sessions codegen:picture]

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
end
