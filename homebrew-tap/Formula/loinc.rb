class Loinc < Formula
  desc "Validate LOINC codes, search Loinc.csv, and generate fictional test data"
  homepage "https://loinc-rust.github.io/"
  url "https://github.com/loinc-rust/loinc-rust/archive/refs/tags/v0.4.0.tar.gz"
  sha256 "116e21a2576dd742f6ea12d70ebc69027a7c61f15045f4ddb59842c9e42aac98"
  license any_of: ["MIT", "Apache-2.0"]
  head "https://github.com/loinc-rust/loinc-rust.git", branch: "main"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args(path: "loinc-cli")
  end

  test do
    assert_equal "8480-6\n", shell_output("#{bin}/loinc check-digit 8480")
    assert_match(/\A9\d{6}-\d\n\z/, shell_output("#{bin}/loinc fake codes --count 1"))
  end
end
