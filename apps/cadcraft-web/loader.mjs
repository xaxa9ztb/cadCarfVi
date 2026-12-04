// Loading screen for index.html: trunk's initializer hooks (data-initializer) report the
// download of the .wasm file; this module only updates the page's #cadcraft_loading block.
// The app removes that block once it has started (src/main.rs), or writes its own error there.
const MB = 1024 * 1024;
const el = (id) => document.getElementById(id);
const mb = (bytes) => (bytes / MB).toLocaleString("vi-VN", { minimumFractionDigits: 1, maximumFractionDigits: 1 });

export default function initializer() {
  return {
    onStart() {
      const text = el("cadcraft_loading_text");
      if (text) text.textContent = "Đang tải CADVie…";
    },
    onProgress({ current, total }) {
      const bar = el("cadcraft_loading_bar");
      const detail = el("cadcraft_loading_detail");
      if (bar && total > 0) {
        bar.max = total;
        bar.value = Math.min(current, total);
      }
      if (detail) {
        detail.textContent = total > 0
          ? `${mb(Math.min(current, total))} / ${mb(total)} MB (${Math.floor((100 * Math.min(current, total)) / total)}%)`
          : `${mb(current)} MB`;
      }
      if (total > 0 && current >= total) {
        const text = el("cadcraft_loading_text");
        if (text) text.textContent = "Đã tải xong, đang khởi động…";
        if (bar) bar.removeAttribute("value");
      }
    },
    onFailure(error) {
      const text = el("cadcraft_loading_text");
      const detail = el("cadcraft_loading_detail");
      el("cadcraft_loading_bar")?.remove();
      if (text) text.textContent = "Không tải được ứng dụng. Kiểm tra kết nối mạng rồi tải lại trang.";
      if (detail) detail.textContent = String(error);
    },
  };
}
