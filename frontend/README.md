# GuessTheSong - Frontend

The user interface of a song guessing game where the song is revealed one layer at a time. The fewer layers a player needs, the more points they get.

## Technologies

- React
- Vite
- CSS (flex, grid, `@media`)

## Getting Started

In this folder:

```bash
npm install
npm run dev
```

Open the `http://localhost:...` address shown in the terminal in your browser.

## What Works Now

- Switching between the `Play` and `How to play` tabs
- Opening a new layer with `Unlock next layer` (5 at most)
- Points drop by 200 for each new layer (starting from 1000)
- One health bar is lost for each new layer
- Separate layouts for desktop, tablet and phone

## Not Working Yet

These will be added once the backend and database are connected:

- Playing the song and filling the waveform bars
- Searching for songs and sending a guess (`Submit guess`)
- Skipping a song (`Skip song`)
- Showing instrument names
- Saving player progress

## File Structure

| File | Purpose |
|---|---|
| `src/App.jsx` | Screen structure and logic |
| `src/App.css` | Styling |
| `src/index.css` | Global settings |
| `src/main.jsx` | Mounts the `App` component on the page |
| `index.html` | The page the app loads in |
