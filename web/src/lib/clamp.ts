/** Keeps a long name within the element's max-height by cutting its middle, so the telling end stays. */
export function clamp(text: string) {
  return (element: HTMLElement) => {
    const overflows = () => element.scrollHeight > element.clientHeight + 2;
    const fit = () => {
      element.textContent = text;
      element.title = "";
      if (!overflows()) return;
      let tail = text.slice(-14);
      tail = tail.slice(tail.indexOf(" ") + 1);
      let head = [...text.slice(0, -tail.length)];
      do {
        head = head.slice(0, -1);
        element.textContent = `${head.join("").trimEnd()}… ${tail}`;
      } while (head.length > 4 && overflows());
      element.title = text;
    };

    let width = 0;
    const observer = new ResizeObserver(() => {
      if (element.clientWidth === width) return;
      width = element.clientWidth;
      fit();
    });
    fit();
    observer.observe(element);
    void document.fonts.ready.then(fit);
    return () => observer.disconnect();
  };
}
