class Qtop < Formula
  desc "A tastefully designed process explorer and manager for macOS"
  homepage "https://github.com/nadeesha/qtop"
  url "https://github.com/nadeesha/qtop/releases/download/v__VERSION__/qtop-v__VERSION__-aarch64-apple-darwin.tar.gz"
  sha256 "__SHA256__"
  license "MIT"

  depends_on :macos

  def install
    bin.install "qtop"
  end

  test do
    assert_match "qtop", shell_output("#{bin}/qtop --version 2>&1", 2)
  end
end
