class Loinc < Formula
  desc "Validate LOINC codes, search Loinc.csv, and generate fictional test data"
  homepage "https://loinc-rust.github.io/"
  version "0.6.2"
  license any_of: ["MIT", "Apache-2.0"]

  bottle do
    root_url "https://github.com/loinc-rust/homebrew-tap/releases/download/loinc-0.6.2"
    sha256 cellar: :any_skip_relocation, arm64_big_sur: "c5996a569523e813792f0e2ef92f090989a676bbddda9fa4f476bda2b5e18c95"
    sha256 cellar: :any_skip_relocation, big_sur:       "e87e0b8c18eb0d90128e07489e67732cc27e98d8b6420052224a41cbbf1903b6"
    sha256 cellar: :any_skip_relocation, arm64_linux:   "e661978d7a7373e26458068dea84e0b9d828be6e8c1b2e31160ca57ff28b410a"
    sha256 cellar: :any_skip_relocation, x86_64_linux:  "2a713d91ff5ab071922a5edae08edca71314c69429a434c1b2201e128a0a2f41"
  end

  on_macos do
    on_arm do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.6.2/loinc-0.6.2-aarch64-apple-darwin.tar.gz"
      sha256 "def524bce867644227a3e702f9bb13309e13c5ba0cbcbaca98942e0a717503a3"
    end
    on_intel do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.6.2/loinc-0.6.2-x86_64-apple-darwin.tar.gz"
      sha256 "855df9f099eb005f33641b2e3db0c457a61173872acc3c7e0a66608c4ceaebb0"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.6.2/loinc-0.6.2-aarch64-unknown-linux-musl.tar.gz"
      sha256 "ef8643b31e6e0430073ed6612cb14194e0e9769d6f19656b20a91098d6dedb42"
    end
    on_intel do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.6.2/loinc-0.6.2-x86_64-unknown-linux-musl.tar.gz"
      sha256 "270b7b5e6934ba22afc78efad0c573a0dddbc40b1f64dc35027c5f7b1c8aa6a9"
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
