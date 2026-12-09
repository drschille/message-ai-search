class MessageAiSearch < Formula
  desc "Local sermon search API with a bundled MessageHub corpus"
  homepage "https://github.com/drschille/message-ai-search"
  url "https://github.com/drschille/message-ai-search.git", tag: "v0.1.0"
  version "0.1.0"

  depends_on "rust" => :build

  def install
    system "cargo", "build", "--release", "--locked", "--bin", "message-search"
    bin.install "target/release/message-search"
  end
end
