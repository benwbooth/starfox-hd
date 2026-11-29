#!/usr/bin/env ruby
# Generate a release cask after both architecture DMGs and their SHA-256 sums
# are known. No tap/repository is modified by this tool.

require "optparse"

options = {}
OptionParser.new do |p|
  p.banner = "Usage: generate-cask.rb --version VERSION --repo OWNER/REPO --arm64-sha SHA256 --intel-sha SHA256 --output FILE"
  p.on("--version VERSION") { |v| options[:version] = v }
  p.on("--repo OWNER/REPO") { |v| options[:repo] = v.sub(%r{\Ahttps://github.com/}, "").sub(%r{\.git\z}, "") }
  p.on("--arm64-sha SHA256") { |v| options[:arm64_sha] = v }
  p.on("--intel-sha SHA256") { |v| options[:intel_sha] = v }
  p.on("--output FILE") { |v| options[:output] = v }
end.parse!
required = %i[version repo arm64_sha intel_sha output]
missing = required.reject { |key| options[key] && !options[key].empty? }
abort "Missing: #{missing.map { |key| "--#{key.to_s.tr("_", "-")}" }.join(", ")}" unless missing.empty?
abort "SHA256 values must be 64 hexadecimal characters" unless [options[:arm64_sha], options[:intel_sha]].all? { |s| s.match?(/\A[0-9a-fA-F]{64}\z/) }

version = options[:version]
repo = options[:repo]
url_base = "https://github.com/#{repo}/releases/download/v#{version}"
arm_url = "#{url_base}/StarFoxHD-#{version}-macos-arm64.dmg"
intel_url = "#{url_base}/StarFoxHD-#{version}-macos-x86_64.dmg"

content = <<~RUBY
  cask "starfox-hd" do
    version "#{version}"

    on_arm do
      url "#{arm_url}"
      sha256 "#{options[:arm64_sha].downcase}"
    end
    on_intel do
      url "#{intel_url}"
      sha256 "#{options[:intel_sha].downcase}"
    end

    name "Star Fox HD"
    desc "Rust reimplementation of Star Fox and Star Fox 2 HD"
    homepage "https://github.com/#{repo}"

    app "Star Fox HD.app"
    app "Star Fox 2 HD.app"
  end
RUBY

File.write(options[:output], content)
puts options[:output]
