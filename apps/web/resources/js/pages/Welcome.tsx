import React, { useMemo, useRef, useState } from 'react';

type NodeKind = 'Card' | 'Image' | 'Table' | 'SearchBar' | 'Form' | 'WhatsAppAction' | 'Button';

interface FluidNode {
  id: string;
  kind: NodeKind;
  label: string;
  x: number;
  y: number;
  w: number;
  h: number;
  bindings: Record<string, string>;
  children: string[];
}

const INITIAL_NODES: FluidNode[] = [
  { id: 'search-1', kind: 'SearchBar', label: 'بحث المنتجات', x: 40, y: 40, w: 180, h: 52, bindings: {}, children: [] },
  { id: 'table-1', kind: 'Table', label: 'جدول المنتجات', x: 40, y: 130, w: 260, h: 120, bindings: {}, children: [] },
  { id: 'wa-1', kind: 'WhatsAppAction', label: 'إشعار واتساب', x: 350, y: 40, w: 170, h: 52, bindings: {}, children: [] },
  { id: 'form-1', kind: 'Form', label: 'فورم الطلبات', x: 350, y: 130, w: 240, h: 120, bindings: {}, children: [] },
  { id: 'img-1', kind: 'Image', label: 'صورة غلاف', x: 40, y: 290, w: 160, h: 56, bindings: {}, children: [] },
  { id: 'card-1', kind: 'Card', label: 'كارت عرض', x: 250, y: 290, w: 220, h: 100, bindings: {}, children: [] },
];

function getMergeRule(source: NodeKind, target: NodeKind): { key: string; value: string; desc: string } | null {
  if (source === 'SearchBar' && target === 'Table') {
    return { key: 'searchable', value: 'true', desc: 'تم دمج البحث داخل الجدول تلقائياً' };
  }
  if (source === 'WhatsAppAction' && target === 'Form') {
    return { key: 'on_submit', value: 'whatsapp_notify', desc: 'تم ربط الفورم بإرسال إشعار واتساب' };
  }
  if (source === 'Image' && target === 'Card') {
    return { key: 'cover_image', value: 'attached', desc: 'الكارت امتص الصورة كغلاف علوي' };
  }
  if (source === 'Button' && target === 'Form') {
    return { key: 'submit_action', value: 'enabled', desc: 'تمت إضافة زر الإرسال للفورم' };
  }
  return null;
}

export default function Welcome() {
  const [nodes, setNodes] = useState<FluidNode[]>(INITIAL_NODES);
  const [draggingId, setDraggingId] = useState<string | null>(null);
  const [hoverTargetId, setHoverTargetId] = useState<string | null>(null);
  const [statusMsg, setStatusMsg] = useState<string>('اسحب أي عنصر فوق عنصر متوافق عشان تشوف الدمج السائل (Fluid Merge)');
  const [statusType, setStatusType] = useState<'info' | 'merged' | 'ai'>('info');
  const dragOffset = useRef({ x: 0, y: 0 });
  const canvasRef = useRef<HTMLDivElement>(null);

  const overlaps = (a: FluidNode, b: FluidNode) =>
    a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y;

  const onPointerDown = (e: React.PointerEvent, node: FluidNode) => {
    e.currentTarget.setPointerCapture(e.pointerId);
    const rect = canvasRef.current?.getBoundingClientRect();
    if (!rect) return;
    dragOffset.current = { x: e.clientX - rect.left - node.x, y: e.clientY - rect.top - node.y };
    setDraggingId(node.id);
  };

  const onPointerMove = (e: React.PointerEvent) => {
    if (!draggingId || !canvasRef.current) return;
    const rect = canvasRef.current.getBoundingClientRect();
    const nx = Math.max(8, Math.min(rect.width - 170, e.clientX - rect.left - dragOffset.current.x));
    const ny = Math.max(8, Math.min(rect.height - 60, e.clientY - rect.top - dragOffset.current.y));

    setNodes((prev) => {
      const updated = prev.map((n) => (n.id === draggingId ? { ...n, x: nx, y: ny } : n));
      const active = updated.find((n) => n.id === draggingId);
      const target = active ? updated.find((n) => n.id !== active.id && overlaps(active, n)) : undefined;
      setHoverTargetId(target ? target.id : null);
      return updated;
    });
  };

  const onPointerUp = () => {
    if (!draggingId) return;
    if (hoverTargetId) {
      const source = nodes.find((n) => n.id === draggingId);
      const target = nodes.find((n) => n.id === hoverTargetId);
      if (source && target) {
        const rule = getMergeRule(source.kind, target.kind);
        if (rule) {
          setNodes((prev) =>
            prev
              .filter((n) => n.id !== source.id)
              .map((n) =>
                n.id === target.id
                  ? {
                      ...n,
                      bindings: { ...n.bindings, [rule.key]: rule.value },
                      children: [...n.children, source.label],
                    }
                  : n
              )
          );
          setStatusMsg(`Fluid Merge: ${rule.desc}`);
          setStatusType('merged');
        } else {
          setStatusMsg(`NeedsAiBridge (laravel-gemini): لا توجد قاعدة جاهزة لدمج ${source.kind} داخل ${target.kind}`);
          setStatusType('ai');
        }
      }
    }
    setDraggingId(null);
    setHoverTargetId(null);
  };

  const addNode = (kind: NodeKind, label: string) => {
    const id = `${kind.toLowerCase()}-${Date.now().toString().slice(-4)}`;
    setNodes((prev) => [
      ...prev,
      { id, kind, label, x: 40 + (prev.length * 18) % 240, y: 40 + (prev.length * 18) % 200, w: 180, h: 64, bindings: {}, children: [] },
    ]);
  };

  const generatedHtml = useMemo(() => {
    const sorted = [...nodes].sort((a, b) => a.y - b.y);
    const rows: FluidNode[][] = [];
    for (const n of sorted) {
      const last = rows[rows.length - 1];
      if (last && Math.abs(n.y - last[0].y) <= 28) {
        last.push(n);
      } else {
        rows.push([n]);
      }
    }
    const body = rows
      .map((row) => {
        row.sort((a, b) => a.x - b.x);
        const cls = row.length > 1 ? 'flex flex-wrap items-center gap-4' : 'flex flex-col gap-4';
        const items = row
          .map((n) => {
            const attrs = Object.entries(n.bindings)
              .map(([k, v]) => ` data-${k}="${v}"`)
              .join('');
            return `    <div id="${n.id}"${attrs} class="rounded-xl border p-4">${n.label}</div>`;
          })
          .join('\n');
        return `  <section class="${cls}">\n${items}\n  </section>`;
      })
      .join('\n');
    return `<main class="flex flex-col gap-6 p-6">\n${body}\n</main>`;
  }, [nodes]);

  return (
    <div className="min-h-screen bg-zinc-950 text-zinc-100 p-4 md:p-6 font-sans">
      <header className="flex flex-wrap items-center justify-between gap-4 pb-4 border-b border-zinc-800">
        <div>
          <h1 className="text-2xl font-bold tracking-tight text-cyan-400">LiquiCode</h1>
          <p className="text-xs text-zinc-400">Powered by Fluid AST (Rust) + Laravel Rust</p>
        </div>
        <div className="flex flex-wrap gap-2">
          <button onClick={() => addNode('SearchBar', 'شريط بحث')} className="px-3 py-1.5 text-xs rounded-lg bg-zinc-800 hover:bg-zinc-700">+ SearchBar</button>
          <button onClick={() => addNode('Table', 'جدول بيانات')} className="px-3 py-1.5 text-xs rounded-lg bg-zinc-800 hover:bg-zinc-700">+ Table</button>
          <button onClick={() => addNode('Button', 'زر إرسال')} className="px-3 py-1.5 text-xs rounded-lg bg-zinc-800 hover:bg-zinc-700">+ Button</button>
          <button
            onClick={() => {
              setNodes(INITIAL_NODES);
              setStatusMsg('تمت إعادة ضبط اللوحة السائلة');
              setStatusType('info');
            }}
            className="px-3 py-1.5 text-xs rounded-lg bg-cyan-500/20 text-cyan-300 border border-cyan-500/40 hover:bg-cyan-500/30"
          >
            إعادة ضبط
          </button>
        </div>
      </header>

      <div
        className={`mt-4 px-4 py-2.5 rounded-xl text-sm border ${
          statusType === 'merged'
            ? 'bg-emerald-500/10 border-emerald-500/40 text-emerald-300'
            : statusType === 'ai'
            ? 'bg-amber-500/10 border-amber-500/40 text-amber-300'
            : 'bg-zinc-900 border-zinc-800 text-zinc-300'
        }`}
      >
        {statusMsg}
      </div>

      <div className="mt-4 grid grid-cols-1 lg:grid-cols-3 gap-4">
        <div
          ref={canvasRef}
          onPointerMove={onPointerMove}
          onPointerUp={onPointerUp}
          className="lg:col-span-2 relative h-[520px] rounded-2xl border border-zinc-800 bg-[radial-gradient(#27272a_1px,transparent_1px)] [background-size:20px_20px] overflow-hidden select-none"
        >
          {nodes.map((node) => {
            const isDragging = draggingId === node.id;
            const isTarget = hoverTargetId === node.id;
            return (
              <div
                key={node.id}
                onPointerDown={(e) => onPointerDown(e, node)}
                style={{ left: node.x, top: node.y, width: node.w, minHeight: node.h }}
                className={`absolute p-3 rounded-xl border cursor-grab active:cursor-grabbing transition-shadow ${
                  isDragging
                    ? 'z-30 scale-105 shadow-2xl shadow-cyan-500/20 border-cyan-400 bg-zinc-900/95'
                    : isTarget
                    ? 'z-20 ring-2 ring-emerald-400 border-emerald-400 bg-emerald-950/60 scale-[1.03]'
                    : 'z-10 border-zinc-700 bg-zinc-900/90 hover:border-zinc-500'
                }`}
              >
                <div className="flex items-center justify-between text-[10px] uppercase tracking-wider text-zinc-400 mb-1">
                  <span>{node.kind}</span>
                  <span>({Math.round(node.x)}, {Math.round(node.y)})</span>
                </div>
                <div className="font-medium text-sm text-zinc-100">{node.label}</div>
                {Object.keys(node.bindings).length > 0 && (
                  <div className="mt-2 flex flex-wrap gap-1">
                    {Object.entries(node.bindings).map(([k, v]) => (
                      <span key={k} className="px-2 py-0.5 text-[10px] rounded-full bg-emerald-500/20 text-emerald-300 border border-emerald-500/30">
                        {k}: {v}
                      </span>
                    ))}
                  </div>
                )}
              </div>
            );
          })}
        </div>

        <div className="rounded-2xl border border-zinc-800 bg-zinc-900/70 p-4 flex flex-col">
          <div className="flex items-center justify-between mb-2">
            <h2 className="text-sm font-semibold text-zinc-200">Fluid AST → Live HTML</h2>
            <button
              onClick={() => navigator.clipboard.writeText(generatedHtml)}
              className="px-2.5 py-1 text-xs rounded-md bg-zinc-800 hover:bg-zinc-700 text-zinc-200"
            >
              نسخ الكود
            </button>
          </div>
          <pre className="flex-1 text-xs text-cyan-300 bg-zinc-950 p-3 rounded-xl border border-zinc-800 overflow-auto whitespace-pre-wrap">
            {generatedHtml}
          </pre>
        </div>
      </div>
    </div>
  );
}
