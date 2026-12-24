class Loinc < Formula
  desc "Validate LOINC codes, search Loinc.csv, and generate fictional test data"
  homepage "https://loinc-rust.github.io/"
  version "0.6.0"
  license any_of: ["MIT", "Apache-2.0"]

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
