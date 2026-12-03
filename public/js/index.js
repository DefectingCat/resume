export function name() {
    return "xfy";
}

const exportScale = 1.75;
const pageMargin = 10;

function loadScript(filename) {
    return new Promise((resolve, reject) => {
        const script = document.createElement("script");
        script.src = `./public/js/${filename}`;
        script.addEventListener("load", () => {
            script.remove();
            resolve();
        });
        script.addEventListener("error", () => {
            script.remove();
            reject(new Error(`Unable to load ${filename}`));
        });
        document.body.appendChild(script);
    });
}

function measureTextRows(clonedDocument, content) {
    const origin = content.getBoundingClientRect().top;
    const walker = clonedDocument.createTreeWalker(content, NodeFilter.SHOW_TEXT);
    const range = clonedDocument.createRange();
    const rows = [];

    for (let node = walker.nextNode(); node; node = walker.nextNode()) {
        if (!node.textContent.trim()) {
            continue;
        }
        range.selectNodeContents(node);
        for (const rect of range.getClientRects()) {
            if (rect.width && rect.height) {
                rows.push({
                    top: Math.floor((rect.top - origin) * exportScale),
                    bottom: Math.ceil((rect.bottom - origin) * exportScale),
                });
            }
        }
    }

    // Moving the break above a line can put it inside another column's text.
    return rows.sort((a, b) => b.bottom - a.bottom);
}

function pageBreak(rows, start, limit) {
    let end = limit;
    for (const row of rows) {
        if (row.top < end && end < row.bottom) {
            end = row.top;
        }
    }
    return end > start ? end : limit;
}

export async function download() {
    const content = document.querySelector("#content");
    if (!content) {
        throw new Error("Resume content not found");
    }

    await Promise.all([
        loadScript("html2canvas-pro.min.js"),
        loadScript("jspdf.umd.min.js"),
    ]);

    let rows = [];
    let entryStarts = [];
    const canvas = await window.html2canvas(content, {
        windowWidth: 1024,
        scale: exportScale,
        logging: false,
        onclone(clonedDocument, clonedContent) {
            clonedContent.style.borderRadius = "0";
            clonedContent.style.boxShadow = "none";
            rows = measureTextRows(clonedDocument, clonedContent);
            const origin = clonedContent.getBoundingClientRect().top;
            entryStarts = Array.from(
                clonedContent.querySelectorAll(".job, .project-card"),
                (entry) => Math.floor((entry.getBoundingClientRect().top - origin) * exportScale),
            );
        },
    });

    const pdf = new window.jspdf.jsPDF();
    const pageSize = pdf.internal.pageSize;
    const imageWidth = pageSize.getWidth() - 2 * pageMargin;
    const millimetersPerPixel = imageWidth / canvas.width;
    const pageHeight = Math.floor((pageSize.getHeight() - 2 * pageMargin) / millimetersPerPixel);
    const page = document.createElement("canvas");
    page.width = canvas.width;
    const pageContext = page.getContext("2d");

    for (let start = 0; start < canvas.height;) {
        const limit = Math.min(start + pageHeight, canvas.height);
        const entryBreak = entryStarts.findLast(
            (top) => top <= limit && top >= start + pageHeight * 0.8,
        );
        const end = limit === canvas.height ? limit : pageBreak(rows, start, entryBreak ?? limit);
        page.height = end - start;
        pageContext.drawImage(
            canvas, 0, start, page.width, page.height,
            0, 0, page.width, page.height,
        );
        if (start > 0) {
            pdf.addPage();
        }
        const imageHeight = page.height * millimetersPerPixel;
        pdf.addImage(page, "PNG", pageMargin, pageMargin, imageWidth, imageHeight, undefined, "FAST");
        start = end;
    }

    pdf.save("resume-lilinjun.pdf");
}
