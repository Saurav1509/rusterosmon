import express from 'express';
import { WebSocketServer } from 'ws';
import http from 'http';
import path from 'path';

const app = express();
const server = http.createServer(app);
const wss = new WebSocketServer({ server });

// Serve static files
app.use(express.static(path.join(__dirname, '../public')));

// API proxy to Rust agent
app.get('/api/metrics', async (req, res) => {
  try {
    const response = await fetch('http://localhost:3000/api/metrics');
    const data = await response.json();
    res.json(data);
  } catch (error) {
    res.status(500).json({ error: 'Failed to fetch metrics from Rust agent' });
  }
});

// WebSocket for real-time updates
wss.on('connection', (ws) => {
  console.log('Client connected');
  
  const interval = setInterval(async () => {
    try {
      const response = await fetch('http://localhost:3000/api/metrics');
      const data = await response.json();
      ws.send(JSON.stringify(data));
    } catch (error) {
      console.error('Failed to fetch metrics:', error);
    }
  }, 2000);

  ws.on('close', () => {
    clearInterval(interval);
    console.log('Client disconnected');
  });
});

const PORT = process.env.PORT || 8080;
server.listen(PORT, () => {
  console.log(`Web interface running on http://localhost:${PORT}`);
});
