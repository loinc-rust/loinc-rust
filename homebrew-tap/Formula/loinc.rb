class Loinc < Formula
  desc "Validate LOINC codes, search Loinc.csv, and generate fictional test data"
  homepage "https://loinc-rust.github.io/"
  version "0.5.0"
  license any_of: ["MIT", "Apache-2.0"]

  on_macos do
    on_arm do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.5.0/loinc-0.5.0-aarch64-apple-darwin.tar.gz"
      sha256 "c063b023a4ab9446d29c68061000b25e89a37fe5285ed57a2b1ca416b4f580b4"
    end
    on_intel do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.5.0/loinc-0.5.0-x86_64-apple-darwin.tar.gz"
      sha256 "6f762faef2e1afbf30b35b91b83316301c5eb78254ecaf4dba93bd138a57cad2"
    end
  end

  on_linux do
    on_arm do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.5.0/loinc-0.5.0-aarch64-unknown-linux-musl.tar.gz"
      sha256 "8229135b8d99ffccdf8675d11f946528211e00fb0148e4654c641f6e6df13b9c"
    end
    on_intel do
      url "https://github.com/loinc-rust/loinc-rust/releases/download/v0.5.0/loinc-0.5.0-x86_64-unknown-linux-musl.tar.gz"
      sha256 "e7a323215cbbdad0675bd6c5a5559a2dfd6d6f4a50c96312c13bd018b7dd6af0"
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
