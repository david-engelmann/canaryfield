class Canaryfield < Formula
  desc "Plant 264 real defect classes into scratch copies and score which CI gates catch each one"
  homepage "https://david-engelmann.github.io/canaryfield/"
  version "0.62.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/david-engelmann/canaryfield/releases/download/v0.62.0/canaryfield-v0.62.0-aarch64-apple-darwin.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    end

    on_intel do
      url "https://github.com/david-engelmann/canaryfield/releases/download/v0.62.0/canaryfield-v0.62.0-x86_64-apple-darwin.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/david-engelmann/canaryfield/releases/download/v0.62.0/canaryfield-v0.62.0-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    end

    on_intel do
      url "https://github.com/david-engelmann/canaryfield/releases/download/v0.62.0/canaryfield-v0.62.0-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "0000000000000000000000000000000000000000000000000000000000000000"
    end
  end

  def install
    bin.install "canaryfield"
  end

  test do
    assert_match "canaryfield #{version}", shell_output("#{bin}/canaryfield --version")
  end
end
