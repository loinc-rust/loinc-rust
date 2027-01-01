class Loinc < Formula
  desc "Validate LOINC codes, search Loinc.csv, and generate fictional test data"
  homepage "https://loinc-rust.github.io/"
  version "0.7.2"
  license any_of: ["MIT", "Apache-2.0"]

  bottle do
    root_url "https://github.com/loinc-rust/homebrew-tap/releases/download/loinc-0.7.2"
    sha256 cellar: :any_skip_relocation, arm64_big_sur: "3cb05310ab20166b8a7a6ac3d5b5515fc35e0790aef0973cc8b1ff9321f514a2"
    sha256 cellar: :any_skip_relocation, big_sur:       "b1d6eada3945fb2c28593ce71909d5e93be68720346e44a5bbf96615e27bfee5"
    sha256 cellar: :any_skip_relocation, arm64_linux:   "0061e7c4c767ad386c76e463dcc472b96c140095aca50ec0f4c73f7830dc599e"
    sha256 cellar: :any_skip_relocation, x86_64_linux:  "ae0c69db4d74e116c13c86ab7ffea17dcec558c6d30dcbc2101aacffa96a673d"
  end

  on_macos do
    on_arm do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.7.2/loinc-0.7.2-aarch64-apple-darwin.tar.gz"
      sha256 "3424cdb4434c8f7b973771556deac57c37267205970464b749f1602c32840283"
    end
    on_intel do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.7.2/loinc-0.7.2-x86_64-apple-darwin.tar.gz"
      sha256 "fa0b8658dc7481f0f299bc9517a525ca6729d57ce5a9697000fd5ac017ff7625"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.7.2/loinc-0.7.2-aarch64-unknown-linux-musl.tar.gz"
      sha256 "0e2eaa67baa2aba5e55da64634050e1a093bff5c08d9e3900fb2965fa702c5d9"
    end
    on_intel do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.7.2/loinc-0.7.2-x86_64-unknown-linux-musl.tar.gz"
      sha256 "9333e7a0174eca47fca9689fe6bf9b492e86ff4ac74ca1d26441224e6667b540"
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
