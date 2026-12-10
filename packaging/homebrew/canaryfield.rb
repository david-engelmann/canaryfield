class Canaryfield < Formula
  desc "Plant 264 real defect classes into scratch copies and score which CI gates catch each one"
  homepage "https://david-engelmann.github.io/canaryfield/"
  version "0.62.0"
  license "MIT"

  on_macos do
    on_arm do
      url "https://github.com/david-engelmann/canaryfield/releases/download/v0.62.0/canaryfield-v0.62.0-aarch64-apple-darwin.tar.gz"
      sha256 "266b5ff09e3c3e7293d5539a56faecc6d28462d95a84177348f1f313a19277d7"
    end

    on_intel do
      url "https://github.com/david-engelmann/canaryfield/releases/download/v0.62.0/canaryfield-v0.62.0-x86_64-apple-darwin.tar.gz"
      sha256 "3e3f2fb2095702ff904616dab36af415b6735e71502a8b3b94f767202a5ed05b"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/david-engelmann/canaryfield/releases/download/v0.62.0/canaryfield-v0.62.0-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "83cc9db3fc222108e9192a54e13da0e90f00a481390a9f5bdeeade1714423603"
    end

    on_intel do
      url "https://github.com/david-engelmann/canaryfield/releases/download/v0.62.0/canaryfield-v0.62.0-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "805379b200c5b90d7425ca0e499b3826eff6b4cc687b3592bfd4acfeaac45f30"
    end
  end

  def install
    bin.install "canaryfield"
  end

  test do
    assert_match "canaryfield #{version}", shell_output("#{bin}/canaryfield --version")
  end
end
