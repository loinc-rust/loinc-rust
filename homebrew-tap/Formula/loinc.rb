class Loinc < Formula
  desc "Validate LOINC codes, search Loinc.csv, and generate fictional test data"
  homepage "https://loinc-rust.github.io/"
  version "0.7.0"
  license any_of: ["MIT", "Apache-2.0"]

  bottle do
    root_url "https://github.com/loinc-rust/homebrew-tap/releases/download/loinc-0.7.0"
    sha256 cellar: :any_skip_relocation, arm64_big_sur: "e0e61a2c637d986b6a1a2d1215a414b253941f65284476838508738761a08672"
    sha256 cellar: :any_skip_relocation, big_sur:       "aecccbbd10d7b66d4be14bb5d75d64b08a3b57d450ec7feb73ebe8e28f7e66a7"
    sha256 cellar: :any_skip_relocation, arm64_linux:   "213e9ec09a83811b355134df0f6674bf07a8a0ad8d66549d80d16a0a7d8e8fa4"
    sha256 cellar: :any_skip_relocation, x86_64_linux:  "6f62354ef81e75ae7deb13f770fc0ce96013e6d259c361f0d171d0f94c58252a"
  end

  on_macos do
    on_arm do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.7.0/loinc-0.7.0-aarch64-apple-darwin.tar.gz"
      sha256 "bad553483f6078a05fe571bf1a851a7d3c84e18ec393e0c60882269b5331f1ce"
    end
    on_intel do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.7.0/loinc-0.7.0-x86_64-apple-darwin.tar.gz"
      sha256 "3fd95457204be66fcfc8722fd4fb03e28576d56a86b17f7205b5ca1af109a4f7"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.7.0/loinc-0.7.0-aarch64-unknown-linux-musl.tar.gz"
      sha256 "dd79f01655d0879aa8b49f794eda892a32d7c1488c5e306a799eba714806a666"
    end
    on_intel do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.7.0/loinc-0.7.0-x86_64-unknown-linux-musl.tar.gz"
      sha256 "f23f9811a3a34708c884fb20dfafc9fbc5149bcd0da0153a2701acea3f056ecf"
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
