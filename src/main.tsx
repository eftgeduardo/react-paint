import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import './index.css'
import App from './App.tsx'
import Canvas from './Canvas.tsx'

createRoot(document.getElementById('root')!).render(
  <Canvas></Canvas>
)
