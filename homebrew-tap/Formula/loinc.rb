class Loinc < Formula
  desc "Validate LOINC codes, search Loinc.csv, and generate fictional test data"
  homepage "https://loinc-rust.github.io/"
  version "0.4.0"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    on_arm do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.4.0/loinc-0.4.0-aarch64-apple-darwin.tar.gz"
      sha256 "4fac59b01fb381326ae77d200b54d4382a788c82a946930e495f55696f5d0013"
    end
    on_intel do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.4.0/loinc-0.4.0-x86_64-apple-darwin.tar.gz"
      sha256 "784e88ffc76ac206513f980d848819fd1235bbddc0fbaff839baf1b6ff94019f"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.4.0/loinc-0.4.0-aarch64-unknown-linux-musl.tar.gz"
      sha256 "2c26abcbd5574d6e58acad949c215241ac766a36d212a20977e4109341a65913"
    end
    on_intel do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.4.0/loinc-0.4.0-x86_64-unknown-linux-musl.tar.gz"
      sha256 "762e2d65112e5145f5ff5d734742de2d8d7c6bb88508a1a5915ad9f4d6cf2853"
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
