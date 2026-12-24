class Loinc < Formula
  desc "Validate LOINC codes, search Loinc.csv, and generate fictional test data"
  homepage "https://loinc-rust.github.io/"
  version "0.6.0"
  license any_of: ["MIT", "Apache-2.0"]

  bottle do
    root_url "https://github.com/loinc-rust/homebrew-tap/releases/download/loinc-0.6.0"
    sha256 cellar: :any_skip_relocation, arm64_big_sur: "46c4c5a2fe0b718a7b4716bb30f5d60d361081f1ddabc56287a3f02ada101b68"
    sha256 cellar: :any_skip_relocation, big_sur:       "9f34432a8d8eceaf054884e687f4517b81c2a800e44ba349681d717e47ab322b"
    sha256 cellar: :any_skip_relocation, arm64_linux:   "c7a1d6600c72b4567b9be080cca21d2acc8007b2a192f9112b7613189ab565d9"
    sha256 cellar: :any_skip_relocation, x86_64_linux:  "5d3ecaec178550253838876c9e3f07f7bcf091c285c9a9ea61c35c303928e3aa"
  end

  on_macos do
    on_arm do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.6.0/loinc-0.6.0-aarch64-apple-darwin.tar.gz"
      sha256 "67941b4d70a5c5786fd8de801261ae9a7ab737ccbd397055e489cad949e4cb79"
    end
    on_intel do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.6.0/loinc-0.6.0-x86_64-apple-darwin.tar.gz"
      sha256 "9144df6ec80c00a7c1f40ab397d5af990e2ab0d5a1d42dc10e4e656c0f933e8f"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.6.0/loinc-0.6.0-aarch64-unknown-linux-musl.tar.gz"
      sha256 "d9c154eb42a6a86f529102299aff9f8d16e1214cc90c799a112b980fe616d61d"
    end
    on_intel do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.6.0/loinc-0.6.0-x86_64-unknown-linux-musl.tar.gz"
      sha256 "2beb78b3b118ac39b5c37584d6c35ee707518dcfaa81448d070f2c0776986837"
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
