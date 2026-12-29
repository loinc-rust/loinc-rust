class Loinc < Formula
  desc "Validate LOINC codes, search Loinc.csv, and generate fictional test data"
  homepage "https://loinc-rust.github.io/"
  version "0.7.1"
  license any_of: ["MIT", "Apache-2.0"]

  bottle do
    root_url "https://github.com/loinc-rust/homebrew-tap/releases/download/loinc-0.7.1"
    sha256 cellar: :any_skip_relocation, arm64_big_sur: "48bad6ef53eb02eb5145009e1cbdd7087659e73962669323c6feab33a960fca1"
    sha256 cellar: :any_skip_relocation, big_sur:       "f601e3a30177b9174c86bf8636b8100f787e4bc41fb2a1cd60e0a2cb2a1c1a71"
    sha256 cellar: :any_skip_relocation, arm64_linux:   "5b5d5080b404d25bf9309df22d015d8ef1d599ccd4e1b90c4a34b6144e57a48f"
    sha256 cellar: :any_skip_relocation, x86_64_linux:  "bb0789a1b797569dc5e0fcc486104f786c6e2a89bf5634c7aba660de227c1a7b"
  end

  on_macos do
    on_arm do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.7.1/loinc-0.7.1-aarch64-apple-darwin.tar.gz"
      sha256 "1b32f7224e35fededffed9d134e343ebcd638b64fe7dc245c21e83eb04e71b2c"
    end
    on_intel do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.7.1/loinc-0.7.1-x86_64-apple-darwin.tar.gz"
      sha256 "562772768f130020c40cced2ce40a61f2741c60d0e8b2f3617b1b6cf1113e6e1"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.7.1/loinc-0.7.1-aarch64-unknown-linux-musl.tar.gz"
      sha256 "272419e95698e689166446467f96fe8dfc9f4af2712917918ee5f5bb068cb9de"
    end
    on_intel do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.7.1/loinc-0.7.1-x86_64-unknown-linux-musl.tar.gz"
      sha256 "7f43ffef89cdaad39811ca77dc4d7875d972c5741157d2e2f81a8e46a976da3d"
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
