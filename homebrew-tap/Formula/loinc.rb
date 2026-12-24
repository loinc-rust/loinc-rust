class Loinc < Formula
  desc "Validate LOINC codes, search Loinc.csv, and generate fictional test data"
  homepage "https://loinc-rust.github.io/"
  version "0.5.1"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    on_arm do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.5.1/loinc-0.5.1-aarch64-apple-darwin.tar.gz"
      sha256 "df99075a3a5034a6ecbc49ba581bf1a22cefc374419fb617bf24143764c75a71"
    end
    on_intel do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.5.1/loinc-0.5.1-x86_64-apple-darwin.tar.gz"
      sha256 "7d25de1814e14ade7c573ff74602340bf4cc9259da6d485b68004c99966318a2"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.5.1/loinc-0.5.1-aarch64-unknown-linux-musl.tar.gz"
      sha256 "a47dc36906293ed1aa941c2efc6ff6194260d887633ab95f34dd438d82ff9d1f"
    end
    on_intel do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.5.1/loinc-0.5.1-x86_64-unknown-linux-musl.tar.gz"
      sha256 "5cacfb335adf129e3786dfd45139ffd44fbf3bbd2a71b203b566c0f20adaeacd"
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
