class Loinc < Formula
  desc "Validate LOINC codes, search Loinc.csv, and generate fictional test data"
  homepage "https://loinc-rust.github.io/"
  version "0.6.1"
  license any_of: ["MIT", "Apache-2.0"]

  bottle do
    root_url "https://github.com/loinc-rust/homebrew-tap/releases/download/loinc-0.6.1"
    sha256 cellar: :any_skip_relocation, arm64_big_sur: "39c295041480a01303139e7290695cfde6288ca657aa855e8f25b750e039402b"
    sha256 cellar: :any_skip_relocation, big_sur:       "5d6548d578d92ce2261b7d3d58c3f5178ad82258d872e1cedee49d9979aedc7d"
    sha256 cellar: :any_skip_relocation, arm64_linux:   "8ed096f55d6e14064b456fcd1d7586530398889441a1fd554b45172bd63c4ae4"
    sha256 cellar: :any_skip_relocation, x86_64_linux:  "bd2c4df607cd45e556585bb36475b02ef7b2a70149c8567147f0c246de7458b6"
  end

  on_macos do
    on_arm do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.6.1/loinc-0.6.1-aarch64-apple-darwin.tar.gz"
      sha256 "0d74c3873a0e7090baa74116883a3195d1bbe65b7fcd0929e052a1507da12774"
    end
    on_intel do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.6.1/loinc-0.6.1-x86_64-apple-darwin.tar.gz"
      sha256 "474057c1ee29ce105cf4e5ccbbbc47308d19b4b7cf2c9ad464ca5acdc6085a39"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.6.1/loinc-0.6.1-aarch64-unknown-linux-musl.tar.gz"
      sha256 "c5b4d511b9da084865b38296d07d84fde003de178baa8d1ad5295a6cb43c4ee1"
    end
    on_intel do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.6.1/loinc-0.6.1-x86_64-unknown-linux-musl.tar.gz"
      sha256 "1450f4c35210bcb2cf71fd180193af439e1b430be767383a0e727f3fcef3f940"
    end
  end

  def install
    bin.install "loinc"
  end

  test do
    assert_equal "8480-6\n", shell_output("#{bin}/loinc check-digit 8480")
    assert_match(/\A9\d{6}-\d\n\z/, shell_output("#{bin}/loinc fake codes --count 1"))
  end
end
