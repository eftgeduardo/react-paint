import React, { useRef, useState } from "react"
import { draw_line, flood_fill } from "./paint-wasm/pkg/paint_wasm"

type Tool = "draw" | "fill"

function Rust_Canvas() {
    const canvasRef = useRef<HTMLCanvasElement>(null);
    const isDrawing = useRef(false);
    const lastPoint = useRef<[number, number] | null>(null);

    const [tool, setTool] = useState<Tool>("draw");
    const [color, setColor] = useState("#000000");

    const hexToRgba = (hex: string): number => {
        const r = parseInt(hex.slice(1, 3), 16);
        const g = parseInt(hex.slice(3, 5), 16);
        const b = parseInt(hex.slice(5, 7), 16);
        return ((r << 24) | (g << 16) | (b << 8) | 0xff) >>> 0;
    };

    const getPixels = () => {
        const canvas = canvasRef.current!;
        return canvas.getContext("2d")!.getImageData(0, 0, canvas.width, canvas.height);
    };

    const putPixels = (imageData: ImageData) => {
        canvasRef.current!.getContext("2d")!.putImageData(imageData, 0, 0);
    };

    const getCanvasPoint = (e: React.MouseEvent<HTMLCanvasElement>): [number, number] => {
        const rect = canvasRef.current!.getBoundingClientRect();
        return [Math.floor(e.clientX - rect.left), Math.floor(e.clientY - rect.top)];
    };

    const handleMouseDown = (e: React.MouseEvent<HTMLCanvasElement>) => {
        const [x, y] = getCanvasPoint(e);

        if (tool === "fill") {
            const img = getPixels();
            flood_fill(new Uint8Array(img.data.buffer), x, y, canvasRef.current!.width, hexToRgba(color), 30);
            putPixels(img);
            return;
        }

        isDrawing.current = true;
        lastPoint.current = [x, y];
    };

    const handleMouseMove = (e: React.MouseEvent<HTMLCanvasElement>) => {
        if (!isDrawing.current || !lastPoint.current) return;
        const [x, y] = getCanvasPoint(e);
        const img = getPixels();
        draw_line(new Uint8Array(img.data.buffer), lastPoint.current[0], lastPoint.current[1], x, y, canvasRef.current!.width, hexToRgba(color), 4);
        putPixels(img);
        lastPoint.current = [x, y];
    };

    const handleMouseUp = () => {
        isDrawing.current = false;
        lastPoint.current = null;
    };

    return (
        <div>
            <div style={{ padding: 8, display: "flex", gap: 12, alignItems: "center" }}>
                <button onClick={() => setTool("draw")} style={{ fontWeight: tool === "draw" ? "bold" : "normal" }}>
                    Draw
                </button>
                <button onClick={() => setTool("fill")} style={{ fontWeight: tool === "fill" ? "bold" : "normal" }}>
                    Fill (Rust)
                </button>
                <input type="color" value={color} onChange={e => setColor(e.target.value)} />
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
