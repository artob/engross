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
