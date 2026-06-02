import React, { useEffect, useRef, useState } from "react"
import { PaintEngine } from "./paint-wasm/pkg/paint_wasm"

function Rust_Canvas() {
    const canvasRef = useRef<HTMLCanvasElement>(null);
    const engineRef = useRef<PaintEngine | null>(null);
    const [tool, setTool] = useState("draw");
    const [color, setColor] = useState("#000000");

    useEffect(() => {
        engineRef.current = new PaintEngine();
        return () => { engineRef.current?.free(); };
    }, []);

    // ── browser API helpers (not logic) ──────────────────────────────────────

    const ctx  = () => canvasRef.current!.getContext("2d")!;
    const canvasWidth = () => canvasRef.current!.width;

    const snapshot = (): [Uint8Array, ImageData] => {
        const img = ctx().getImageData(0, 0, canvasRef.current!.width, canvasRef.current!.height);
        return [new Uint8Array(img.data.buffer), img];
    };

    const canvasPoint = (e: React.MouseEvent<HTMLCanvasElement>): [number, number] => {
        const rect = canvasRef.current!.getBoundingClientRect();
        return [Math.floor(e.clientX - rect.left), Math.floor(e.clientY - rect.top)];
    };

    // ── event relay ──────────────────────────────────────────────────────────

    const handleMouseDown = (e: React.MouseEvent<HTMLCanvasElement>) => {
        const [x, y] = canvasPoint(e);
        const [pixels, img] = snapshot();
        engineRef.current!.mouse_down(pixels, canvasWidth(), x, y);
        ctx().putImageData(img, 0, 0);
    };

    const handleMouseMove = (e: React.MouseEvent<HTMLCanvasElement>) => {
        const [x, y] = canvasPoint(e);
        const [pixels, img] = snapshot();
        if (engineRef.current!.mouse_move(pixels, canvasWidth(), x, y))
            ctx().putImageData(img, 0, 0);
    };

    const handleMouseUp = () => engineRef.current!.mouse_up();

    // ── UI ───────────────────────────────────────────────────────────────────

    const handleTool = (t: string) => {
        engineRef.current!.set_tool(t);
        setTool(t);
    };

    const handleColor = (hex: string) => {
        engineRef.current!.set_color(hex);
        setColor(hex);
    };

    return (
        <div>
            <div style={{ padding: 8, display: "flex", gap: 12, alignItems: "center" }}>
                <button onClick={() => handleTool("draw")} style={{ fontWeight: tool === "draw" ? "bold" : "normal" }}>Draw</button>
                <button onClick={() => handleTool("fill")} style={{ fontWeight: tool === "fill" ? "bold" : "normal" }}>Fill (Rust)</button>
                <input type="color" value={color} onChange={e => handleColor(e.target.value)} />
            </div>
            <canvas
                ref={canvasRef}
                style={{ backgroundColor: "white", display: "block" }}
                width={window.innerWidth}
                height={window.innerHeight - 50}
                onMouseDown={handleMouseDown}
                onMouseMove={handleMouseMove}
                onMouseUp={handleMouseUp}
            />
        </div>
    );
}

export default Rust_Canvas
