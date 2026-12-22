class Loinc < Formula
  desc "Validate LOINC codes, search Loinc.csv, and generate fictional test data"
  homepage "https://loinc-rust.github.io/"
  url "https://github.com/loinc-rust/loinc-rust/archive/refs/tags/v0.3.2.tar.gz"
  sha256 "b21945d4e6c1eb89618f14c831309563f236d784190dba1e0cab9d4757b69dfc"
  license any_of: ["MIT", "Apache-2.0"]
  head "https://github.com/loinc-rust/loinc-rust.git", branch: "main"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args(path: "loinc-cli")
  end

  test do
    assert_equal "8480-6\n", shell_output("#{bin}/loinc check-digit 8480")
  end
end
