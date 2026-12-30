# LOINC cho Rust

Phân tích, xác thực và tìm kiếm mã LOINC trong Rust.

[LOINC](https://loinc.org/) (Logical Observation Identifiers Names and Codes) là tiêu chuẩn quốc tế để định danh xét nghiệm, quan sát lâm sàng và tài liệu lâm sàng, giúp hồ sơ sức khỏe trao đổi kết quả với cùng một ý nghĩa. `loinc-rust` phân tích và xác thực mã LOINC, mô hình hóa sáu trục của từng thuật ngữ, đọc bảng `Loinc.csv` chính thức và tìm kiếm trong bộ nhớ, không cần phụ thuộc bên ngoài.

Bản dịch: [العربية](../ar-001/), [বাংলা](../bn-001/), [Cymraeg](../cy-001/), [Dansk](../da-001/), [Deutsch](../de-001/), [English](../en-001/), [Español](../es-001/), [Français](../fr-001/), [हिन्दी](../hi-001/), [Bahasa Indonesia](../id-001/), [Italiano](../it-001/), [日本語](../ja-001/), [한국어](../ko-001/), [Nederlands](../nl-001/), [Português](../pt-001/), [Русский](../ru-001/), [Svenska](../sv-001/), [Kiswahili](../sw-001/), [اردو](../ur-001/), [Tiếng Việt](../vi-001/), [中文](../zh-001/)

> Bản dịch này là bản nháp chưa được người bản ngữ xem xét. Nếu khác với [bản tiếng Anh](../en-001/), bản tiếng Anh là bản chính xác.

## Tự chuẩn bị bảng LOINC của bạn

Crate này **chỉ chứa mã nguồn**. Nội dung LOINC được dùng miễn phí nhưng do Regenstrief Institute phân phối theo [Giấy phép LOINC](https://loinc.org/license/): hãy tải về từ [loinc.org](https://loinc.org/downloads/).

## Sáu trục, một câu hỏi

Mỗi thuật ngữ LOINC nêu một câu hỏi; kết quả là câu trả lời. Một thuật ngữ được xác định bởi sáu phần, ghép lại thành tên đầy đủ: `Glucose:MCnc:Pt:Ser/Plas:Qn` là `2345-7`, nồng độ khối lượng glucose trong huyết thanh hoặc huyết tương.

| Trục | Ý nghĩa | Ví dụ |
| --- | --- | --- |
| Thành phần | Đối tượng được đo hoặc quan sát | Glucose, nhịp tim |
| Thuộc tính | Loại đại lượng | `MCnc` (nồng độ khối lượng), `NRat` (tốc độ) |
| Thời gian | Khoảng thời gian quan sát | `Pt` (thời điểm), `24H` (24 giờ) |
| Hệ thống | Mẫu bệnh phẩm hoặc đối tượng được quan sát | `Ser/Plas` (huyết thanh hoặc huyết tương), `Bld` (máu), `Urine` (nước tiểu) |
| Thang đo | Loại kết quả | `Qn` (định lượng), `Ord` (thứ bậc), `Nom` (định danh), `Nar` (mô tả) |
| Phương pháp | Cách thực hiện, khi điều đó quan trọng (tùy chọn) | Que thử, đếm tự động |

## Crate

| Crate | Mục đích |
| --- | --- |
| [`loinc-rust`](https://crates.io/crates/loinc-rust) | LOINC® cho Rust trong một phụ thuộc duy nhất: mọi thứ trong loinc-core, kèm loinc-fake và loinc-cli qua các tính năng tùy chọn. |
| [`loinc-core`](https://crates.io/crates/loinc-core) | LOINC® cho Rust: mã LOINC với chữ số kiểm tra mod-10, mô hình thuật ngữ sáu trục, trình đọc Loinc.csv và kho thuật ngữ trong bộ nhớ có hỗ trợ tìm kiếm. |
| [`loinc-cli`](https://crates.io/crates/loinc-cli) | Dòng lệnh loinc: kiểm tra mã, tính chữ số kiểm tra, tìm kiếm và lọc Loinc.csv, và tạo các bản phát hành giả lập. |
| [`loinc-fake`](https://crates.io/crates/loinc-fake) | Dữ liệu giả lập dạng LOINC® có hạt giống và tất định: mã, bảng Loinc.csv và các tệp phụ trợ cho kiểm thử, trình diễn và đo hiệu năng. |

## Bắt đầu nhanh

```sh
cargo add loinc-rust
```

```rust
use loinc_rust::prelude::*;

// Parse and validate a LOINC code, mod-10 check digit and all.
let code: LoincCode = "8480-6".parse()?; // Systolic blood pressure
assert_eq!(code.item(), 8480);
assert!("8480-5".parse::<LoincCode>().is_err());

// Compute the check digit for an item number.
assert_eq!(LoincCode::from_item(2345)?.to_string(), "2345-7");

// Load the LOINC table and search it.
let file = std::io::BufReader::new(std::fs::File::open("Loinc.csv")?);
let store = LoincStore::from_reader(file)?;
for term in store.search("glucose serum") {
    println!("{} {}", term.code, term.fully_specified_name());
}
// 2345-7 Glucose:MCnc:Pt:Ser/Plas:Qn
```

- [Tài liệu API](https://docs.rs/loinc-rust): Mọi kiểu và hàm trên docs.rs, kèm ví dụ.
- [Đặc tả](https://github.com/loinc-rust/loinc-rust/blob/main/spec/README.md): Các quy tắc riêng của dự án mà mã nguồn triển khai: mã, chữ số kiểm tra, các trục và định dạng bảng.
- [LOINC tại Regenstrief](https://loinc.org/): Trang LOINC chính thức: tìm kiếm, tài liệu và tải xuống.

## Dòng lệnh

Cài đặt lệnh `loinc` để kiểm tra mã và tìm kiếm bảng LOINC từ shell, hoặc tạo một bản phát hành giả lập để thử mọi thứ mà không cần tải LOINC.

```sh
cargo install loinc-cli

# or with Homebrew (macOS, Linux)
brew install loinc-rust/tap/loinc

# or with apt (Debian, Ubuntu)
sudo install -d -m 755 /etc/apt/keyrings
sudo curl -fsSL https://loinc-rust.github.io/apt/loinc-archive-keyring.gpg -o /etc/apt/keyrings/loinc.gpg
echo "deb [signed-by=/etc/apt/keyrings/loinc.gpg] https://loinc-rust.github.io/apt stable main" | sudo tee /etc/apt/sources.list.d/loinc.list
sudo apt update && sudo apt install loinc

# or with the prebuilt shell installer (macOS, Linux)
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/loinc-rust/loinc-rust/releases/latest/download/loinc-cli-installer.sh | sh

# or with the prebuilt PowerShell installer (Windows)
powershell -ExecutionPolicy Bypass -c "irm https://github.com/loinc-rust/loinc-rust/releases/latest/download/loinc-cli-installer.ps1 | iex"

# or with winget (Windows): not yet available
winget install loinc

# or with Chocolatey (Windows): not yet available
choco install loinc

# or with Scoop (Windows)
scoop bucket add loinc-rust https://github.com/loinc-rust/scoop-bucket
scoop install loinc-rust/loinc
```

```sh
# No data needed
loinc code 8480-6 LP14082-9
loinc check-digit 8480 --prefix LP

# Generate a fictional release, then query it
loinc fake release ./fake --terms 2000 --seed 7
loinc stats ./fake
loinc search ./fake glucose serum
loinc filter ./fake --system Urine --format tsv
```

---

[loinc-rust](https://github.com/loinc-rust/loinc-rust) · Mã nguồn theo giấy phép [Apache-2.0](https://github.com/loinc-rust/loinc-rust/blob/main/loinc-rust.github.io/LICENSE) · Xây dựng bằng [SvelteKit](https://svelte.dev) và [Lily Design System](https://lilydesignsystem.github.io/)

LOINC® là nhãn hiệu đã đăng ký tại Hoa Kỳ của Regenstrief Institute, Inc. Dự án này là một công trình độc lập: không liên kết với, không được bảo trợ hay chứng nhận bởi Regenstrief Institute, và không kèm theo bất kỳ nội dung LOINC nào. Bản quyền nội dung LOINC © thuộc về Regenstrief Institute, Inc. và Ủy ban LOINC, được cung cấp miễn phí theo [Giấy phép LOINC](https://loinc.org/license/).
