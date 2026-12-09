// Makes each part heading of the sidebar ("SQL reference", "Function reference", ...) fold its
// chapters away. A part is its heading and the items after it, up to the next heading. The part
// that holds the current page is always open; the others stay as the reader last left them.
(function () {
    'use strict';
    const KEY = 'pintail-sidebar-collapsed';
    const list = document.querySelector('#mdbook-sidebar .chapter');
    if (!list) {
        return;
    }

    let collapsed;
    try {
        collapsed = new Set(JSON.parse(localStorage.getItem(KEY)) || []);
    } catch (e) {
        collapsed = new Set();
    }
    const save = () => {
        try {
            localStorage.setItem(KEY, JSON.stringify([...collapsed]));
        } catch (e) { /* storage off: folding still works for this page */ }
    };

    // Group the top-level items under their part heading.
    const parts = [];
    for (const item of list.children) {
        if (item.classList.contains('part-title')) {
            parts.push({ title: item, items: [] });
        } else if (parts.length) {
            parts[parts.length - 1].items.push(item);
        }
    }

    for (const part of parts) {
        const name = part.title.textContent.trim();
        const chevron = document.createElement('span');
        chevron.className = 'part-fold-toggle';
        chevron.setAttribute('aria-hidden', 'true');
        chevron.innerHTML = '<div>❱</div>';
        part.title.append(chevron);
        part.title.tabIndex = 0;
        part.title.setAttribute('role', 'button');

        const show = (open) => {
            part.title.classList.toggle('part-expanded', open);
            part.title.setAttribute('aria-expanded', String(open));
            for (const item of part.items) {
                item.classList.toggle('part-hidden', !open);
            }
        };
        const current = part.items.some((item) => item.querySelector('a.active'));
        show(current || !collapsed.has(name));

        const toggle = () => {
            const open = !part.title.classList.contains('part-expanded');
            show(open);
            if (open) {
                collapsed.delete(name);
            } else {
                collapsed.add(name);
            }
            save();
        };
        part.title.addEventListener('click', toggle);
        part.title.addEventListener('keydown', (e) => {
            if (e.key === 'Enter' || e.key === ' ') {
                e.preventDefault();
                toggle();
            }
        });
    }
})();
