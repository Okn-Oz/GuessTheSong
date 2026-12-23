# GuessTheSong – Project Report

## 1. Introduction

GuessTheSong is a website where players guess a song by hearing it one instrument at a time. A round starts with only the drums. The player can then unlock the bass, the guitar, the other instruments and finally the vocals. The fewer layers a player needs, the more points they earn.

Many song quizzes play the first seconds of a track, so they mostly test whether you remember the intro. We wanted a game that makes people listen to the parts inside the music. Can you recognise a song from its drums alone?

The game is for anyone who likes music and wants a different challenge. No account is needed.

## 2. Related work

| Project | How it works | Strengths | Limits |
| --- | --- | --- | --- |
| **Heardle** | Plays the intro of a song and gives six tries to guess it | Simple rules, easy to start | Depends on knowing the intro. Spotify closed the original in May 2023 [1] |
| **SongPop** | Players race to name the song and artist | Live matches and games with friends [2] | Rewards speed, and the song is not split into instruments |
| **Bandle** | Adds instruments one by one, starting with the drums | Closest to our idea, with a daily song and extra song packs [3][4] | The layers are recreated by hand, which takes from 45 minutes to four hours per song [3] |

Bandle already shows that guessing by instrument is fun, so the layer idea itself is not new. Our differences are:

- **Automatic layers:** we split the original recording with Demucs, an open-source music separation model, instead of recreating each part by hand. This makes it easier to add songs.
- **No daily limit:** players can start a new round whenever they want.
- **The player chooses when to pay for a clue:** a new layer costs points, and a wrong guess does not open one.

## 3. Requirements and scope

### Functional requirements

| ID | Requirement | Status on 23 December |
| --- | --- | --- |
| FR-1 | Split a song into separate instrument files | Done |
| FR-2 | Combine the files into five cumulative layers | To do |
| FR-3 | Start a round with a random song, with only the drums open | Backend written |
| FR-4 | Unlock the next layer for 200 points | Backend written |
| FR-5 | Search for a song and submit a guess, with five guesses per round | Backend written |
| FR-6 | Skip a song | Backend written |
| FR-7 | Show the answer and the score when the round ends | Backend written |
| FR-8 | Play the game in the browser | Screen designed, not connected to the backend yet |

### Non-functional requirements

- **NFR-1 (fairness):** the server does not send the song name or the locked layers while a round is active.
- **NFR-2 (speed):** songs are split before the game, so players never wait for the model.
- **NFR-3 (simplicity):** playing needs only a browser, with no registration.

### Nice to have

- Playing several songs in a row as one session.

### Out of scope

- User accounts and leaderboards.
- Splitting songs uploaded by players during the game.

## 4. Design

### Main parts

```mermaid
flowchart LR
    A[Song MP3] --> B[Python + Demucs<br/>splits the song]
    B --> C[Layer files]
    D[(PostgreSQL<br/>songs, layer paths, results)] <--> E[Rust backend]
    C --> E
    E <-->|HTTP API| F[React frontend]
```

- **Song separation (Python, Demucs):** `stem_separator.py` reads the MP3 files in `tracks/songs` and saves six files per song: drums, bass, guitar, piano, other and vocals. It runs once per song, before the game.
- **Backend (Rust, Axum):** starts rounds, unlocks layers, checks guesses, calculates the score and streams the audio.
- **Database (PostgreSQL):** stores song names, the paths of the layer files and the results of finished rounds. The audio itself stays on disk.
- **Frontend (React, Vite):** shows the player, the layers, the guess box and the points.

### Layers and scoring

The order is the same for every song. Each layer includes all the previous ones.

| Layer | What the player hears | Points for a correct guess |
| --- | --- | --- |
| 1 | Drums | 1000 |
| 2 | + Bass | 800 |
| 3 | + Guitar | 600 |
| 4 | + Other instruments, including piano | 400 |
| 5 | + Vocals (full song) | 200 |

A wrong guess uses one of the five guesses. If the player runs out of guesses or skips the song, the score is 0.

### Design decisions

- **Model:** we compared three Demucs models: `htdemucs`, `htdemucs_ft` and `htdemucs_6s`. We chose `htdemucs_6s` because it is the only one of the three that also separates guitar and piano.
- **Five layers instead of six:** our first plan had six layers. We now put the piano in the "other" layer. The Demucs authors also note that the piano output of this model is still weak [5].
- **Game rules on the server:** the backend keeps the state of each round, so players cannot find the answer in the browser.

### Database

There are three tables: `songs`, `song_layers` (five rows for each song) and `game_rounds` (results of finished rounds).

![Database diagram](database/erd.png)

### User interface

The first version of the game screen is written in React. Its buttons do not work yet. The next step is to connect it to the backend.

![Game screen](frontend/src/screenshot.png)

