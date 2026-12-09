class MessageSearch < Formula
  desc "Local sermon search API"
  homepage "https://github.com/drschille/MessageSearch"
  url "https://github.com/drschille/MessageSearch/releases/download/v0.1.0/message-search-0.1.0-source.tar.gz"
  version "0.1.0"
  # Replace with the SHA256 of the published release archive before merging into the tap.
  sha256 "REPLACE_WITH_RELEASE_ARCHIVE_SHA256"
  license "MIT"

  depends_on "rust" => :build

  def install
    system "cargo", "build", "--release", "--bin", "message-search", "--locked"
    bin.install "target/release/message-search"
  end
end
