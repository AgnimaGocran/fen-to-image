// ==UserScript==
// @name         LiChess → Chesslorder
// @namespace    chesslorder
// @version      1.0
// @description  Add a button to copy the current LiChess position image to clipboard via Chesslorder (fen:// protocol)
// @author       You
// @match        https://lichess.org/*
// @grant        none
// ==/UserScript==

(function () {
    'use strict';

    function getFen() {
        // 1. Анализ — текущий узел
        if (window.lichess?.analysis?.node?.fen) {
            return window.lichess.analysis.node.fen;
        }
        // 2. Ввод FEN на странице анализа
        const fenInput = document.querySelector('.copyables input.copyable');
        if (fenInput?.value) return fenInput.value;
        // 3. FEN в URL /analysis/<fen>
        const m = location.pathname.match(/^\/analysis\/(.*)/);
        if (m) return decodeURIComponent(m[1]);
        return null;
    }

    function isFlipped() {
        // LiChess: доска перевернута, если класс orientation-black или data-o="black"
        const board = document.querySelector('.cg-wrap');
        if (!board) return false;
        return board.classList.contains('orientation-black') || board.getAttribute('data-o') === 'black';
    }

    function createButton() {
        const btn = document.createElement('button');
        btn.className = 'fbt';
        btn.title = 'Скопировать картинку';
        btn.innerHTML = `
            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <rect x="9" y="9" width="13" height="13" rx="2" ry="2"></rect>
                <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"></path>
            </svg>`;
        btn.style.cssText = 'display:flex;align-items:center;justify-content:center;width:34px;height:34px;margin-left:4px;';

        btn.addEventListener('click', () => {
            const fen = getFen();
            if (!fen) {
                alert('FEN не найден. Откройте анализ позиции (в меню справа от доски — кнопка Анализ).');
                return;
            }
            const flip = isFlipped();
            let url = 'fen://' + encodeURIComponent(fen);
            if (flip) url += '?flip=1';
            const a = document.createElement('a');
            a.href = url;
            a.style.display = 'none';
            document.body.appendChild(a);
            a.click();
            document.body.removeChild(a);
        });

        return btn;
    }

    function inject() {
        if (document.querySelector('[title="Скопировать картинку"]')) return;
        // Ищем панель под доской (контрольная панель анализа/игры)
        const targets = [
            '.analyse__controls .jumps',           // панель анализа
            '.game__controls .jumps',               // панель игры
            '.round__underboard .analyse-controls', // другие варианты
        ];
        for (const sel of targets) {
            const el = document.querySelector(sel);
            if (el) {
                el.appendChild(createButton());
                return;
            }
        }
    }

    // Пытаемся вставить кнопку сразу и при изменении DOM (LiChess — SPA)
    if (document.readyState === 'complete') {
        inject();
    } else {
        window.addEventListener('load', inject);
    }
    const obs = new MutationObserver(() => {
        if (!document.querySelector('[title="Скопировать картинку"]')) inject();
    });
    obs.observe(document.body, { childList: true, subtree: true });
})();
