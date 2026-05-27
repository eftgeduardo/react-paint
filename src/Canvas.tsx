import React, { use, useLayoutEffect, useState} from "react"

// const colors = ['green', 'blue', 'red', 'yellow', 'orange', 'black']
// const positions = [
//     { top: '15%', left: '45%' },
//     { top: '15%', left: '46%' },
//     { top: '15%', left: '47%' },
//     { top: '17%', left: '45%' },
//     { top: '17%', left: '46%' },
//     { top: '17%', left: '47%' },
// ]

function Canvas() {
    //const [color, setColor] = useState('black')
    const [drawing, setDrawing] = useState(false);
    const [strokes, setStrokes] = useState<[number, number][][]>([]);


    useLayoutEffect( () => {
        
        const canvas = document.getElementById("canvas") as HTMLCanvasElement;
        const ctx = canvas.getContext("2d") ;
        if (!ctx) return;

        ctx.fillStyle = "green";
        ctx.fillRect(10, 10, 150, 100);
        ctx.clearRect(0, 0, canvas.width, canvas.height); // clear before redrawing
        strokes.forEach(stroke => {
            ctx.beginPath();
            stroke.forEach(([x, y], i) => {
                if (i === 0) ctx.moveTo(x, y);
                else ctx.lineTo(x, y);
            });
            ctx.stroke();
        });
    

    },[strokes])
    useLayoutEffect(()=>{
        const handleKeyDown = (e: KeyboardEvent) => {
            if (e.ctrlKey && e.key === 'z') {
                // undo: remove last stroke
                setStrokes(prev => prev.slice(0, -1));
            }
        };
        window.addEventListener('keydown', handleKeyDown);


    },[]);

    const handleMouseDown = (event: React.MouseEvent<HTMLCanvasElement>) =>{
        setDrawing(true);
        const {clientX, clientY} = event;
        setStrokes(prev => [...prev, [[clientX,clientY]]]);
    }
    const handleMouseMove = (event: React.MouseEvent<HTMLCanvasElement>) =>{
        if(!drawing) return;
        const {clientX, clientY} = event;
        setStrokes(prev => {
            const updated = [...prev];
            updated[updated.length - 1] = [...updated[updated.length - 1], [clientX, clientY]];
            return updated;
        });
                
    }
    const handleMouseUp = (event: React.MouseEvent<HTMLCanvasElement>) =>{
        setDrawing(false)
    }

    return <div>
        {/* {colors.map((c, i) => (
            <div
                key={c}
                onClick={() => setColor(c)}
                style={{
                    position: 'absolute',
                    top: positions[i].top,
                    left: positions[i].left,
                    width: '10px',
                    height: '10px',
                    background: c,
                }}
            />
        ))} */}
        <canvas id="canvas" 
            style={{backgroundColor: 'grey'}} 
            width={window.innerWidth}
            height={window.innerHeight}
            onMouseDown={handleMouseDown}
            onMouseMove={handleMouseMove}
            onMouseUp = {handleMouseUp}>
                Canvas
        </canvas>
        </div>;


}

export default Canvas