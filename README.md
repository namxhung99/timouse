# TiMouse

Remap chuột, bàn phím, remote Bluetooth và bút trình chiếu trên **macOS** và **Windows**. Mã nguồn mở, viết bằng Rust.

*A small, fast, open-source mouse / keyboard / remote / presenter remapper for macOS and Windows.*

> Bản 0.1: còn mới. Phần Windows đã biên dịch qua CI nhưng chưa được thử trên máy thật.

## Làm được gì / Features

- **Mọi kiểu chuột**: 3 nút, 5 nút, công thái học, gaming nhiều nút, trackball. Mỗi nút: nhấp, nhấn giữ, kéo 4 hướng, giữ + lăn, kéo để cuộn, kèm phím bổ trợ.
- **Chọn kiểu chuột** trong app: hình chuột và danh sách mọi nút đổi theo. Bấm **Ghi nút** rồi nhấn nút bất kỳ để tìm đúng dòng.
- **Gạt bánh lăn trái/phải và vòng lăn ngang** (kiểu MX) gán được như một phím.
- **Phím và remote**: mọi phím mà hệ điều hành nhận được, gồm phím media. Có mẫu cho bút trình chiếu.
- **Hành động**: phím tắt, nhấp chuột, Mission Control / Task View, chuyển desktop, media, mở app / file / URL.
- **Cuộn**: mượt, đảo chiều riêng cho chuột, Shift cuộn ngang, Ctrl thu phóng, ⌘/Win cuộn nhanh.
- **Theo từng app**: bộ gán và thiết lập cuộn riêng.
- **Nhập config BetterMouse** (`.plist`).
- **Tự mở khi khởi động máy**, chạy ngầm ở thanh menu (macOS) hoặc khay hệ thống (Windows).
- Giao diện **Tiếng Việt / English**, **Sáng / Tối / Theo máy**.
- Phím khẩn cấp **Ctrl + Alt + ⌘/Win + M** để tạm dừng.

## Giới hạn / Limitations

- Số nút chuột: macOS nhận tới 32 nút. Windows chỉ báo 5 nút chuột; nút dư của chuột gaming thường được driver gửi thành phím, gán ở phần phím.
- Chưa phân biệt thiết bị: gán `PageDown` cho bút trình chiếu thì phím `PageDown` trên bàn phím cũng đổi theo.
- Chưa có tính năng riêng của Logitech (HID++): DPI, SmartShift, nút chỉ Logi Options mới đọc được.
- Nút mà thiết bị không gửi thành sự kiện chuột / phím chuẩn thì không gán được.
- Trackpad được giữ nguyên.
- Windows: app chạy quyền admin sẽ không nhận phím từ TiMouse chạy quyền thường.

## Cài đặt / Install

Tải ở [Releases](https://github.com/namxhung99/timouse/releases), hoặc artifact của lần chạy mới nhất trong [Actions](https://github.com/namxhung99/timouse/actions).

**macOS 11+** (Intel và Apple silicon): giải nén, kéo `TiMouse.app` vào Applications. App chưa notarize, nên lần đầu cần chuột phải → Open. Sau đó bật quyền tại System Settings → Privacy & Security → Accessibility. Mỗi lần cập nhật phải cấp lại quyền (chữ ký ad-hoc đổi theo bản build).

**Windows 10 / 11**: chạy `timouse.exe`. Cần WebView2 (Windows 11 có sẵn). App chưa ký số, SmartScreen sẽ hỏi: More info → Run anyway.

Thoát các app cùng loại (BetterMouse, Mos, LinearMouse, Logi Options+…) trước khi dùng.

## Build

```bash
cargo test --release
cargo build --release
scripts/bundle-macos.sh   # macOS: dist/TiMouse.app
```

Nhập config từ dòng lệnh:

```bash
/Applications/TiMouse.app/Contents/MacOS/TiMouse --import ~/Downloads/bettermouse.plist
```

## Cấu trúc / Layout

| File | Vai trò |
| --- | --- |
| `src/engine.rs` | Quyết định làm gì với mỗi sự kiện, không phụ thuộc hệ điều hành, có test |
| `src/platform/` | Hook và giả lập sự kiện: CGEventTap (macOS), low-level hook (Windows) |
| `src/smooth.rs` | Cuộn mượt, ngủ hẳn khi không cuộn |
| `src/import.rs` | Đọc file BetterMouse |
| `ui/` | Giao diện HTML/CSS/JS, chỉ nạp khi mở cửa sổ |

## Credit

**Nam Hùng**

## Giấy phép

[MIT](LICENSE). TiMouse là dự án độc lập, không liên quan tới BetterMouse hay tác giả của nó.
