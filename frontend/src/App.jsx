import { useEffect, useRef, useState } from "react";
import "./App.css";


// Dalga formu çubuk yükseklikleri (px), Figma tasarımından alındı.
const DALGA = [
  8, 49, 17, 29, 13, 13, 22, 28, 43, 25, 49, 13, 34, 9, 10, 14, 34, 31, 40, 42,
  28, 34, 13, 10, 9, 34, 16, 48, 28, 41, 29, 21, 12, 12, 30, 15, 50, 11, 49, 19,
  28, 13, 13, 23, 26, 44, 23, 49, 11, 34, 10, 11, 15, 33, 33, 38, 43, 26, 35, 11,
  9, 8, 35, 18, 47, 31, 39, 30, 19, 12, 12, 31, 12, 50, 14, 48, 21, 27, 13, 13,
  25, 25, 45, 20, 50, 9, 33, 11, 11, 17, 32,
];

// Yeşil (çalınmış) çubuk sayısı
const YESIL_CUBUK = 0;

const KATMANLAR = [
  { ad: "Layer 1", durum: "First layer" },
  { ad: "Layer 2", durum: "2nd layer" },
  { ad: "Layer 3", durum: "3rd layer" },
  { ad: "Layer 4", durum: "4th layer" },
  { ad: "Layer 5", durum: "5th layer" },
];

const ADIMLAR = [
  {
    baslik: "Listen",
    metin: "Your first clue is just the drums. Listen for a familiar beat.",
  },
  {
    baslik: "Unlock a layer",
    metin: "Need another clue? Add bass, guitar, and other instruments.",
  },
  {
    baslik: "Guess the song",
    metin: "Search by song or artist, then submit your guess.",
  },
];

const NASIL_ADIMLARI = [
  { baslik: "Listen", metin: "Your first clue is just the drums." },
  { baslik: "Unlock a layer", metin: "Each new layer costs 200 points." },
  {
    baslik: "Guess the song",
    metin: "Pick a song and submit your guess. You have 5 guesses.",
  },
];

// "How to play" sayfası. onDon: "Back to game" düğmesine basınca çalışır.
function NasilOynanir({ onDon }) {
  return (
    <section className="nasil-oyna">
      <p className="ustetiket">LAYERS / DEMO</p>
      <h2>How to play</h2>
      <p className="altyazi">Every layer is a new clue.</p>

      <ol className="nasil-adimlar">
        {NASIL_ADIMLARI.map((a, i) => (
          <li key={a.baslik}>
            <span className="nasil-no">0{i + 1}</span>
            <div>
              <p className="adim-baslik">{a.baslik}</p>
              <p className="adim-metin">{a.metin}</p>
            </div>
          </li>
        ))}
      </ol>

      <button type="button" className="birincil-buton nasil-dugme" onClick={onDon}>
        Back to game
      </button>
    </section>
  );
}

function KilitIkonu() {
  return (
    <svg
      className="katman-ikon"
      width="18"
      height="18"
      viewBox="0 0 24 24"
      fill="none"
      stroke="#8E8E93"
      strokeWidth="2"
      strokeLinecap="round"
    >
      <rect x="5" y="11" width="14" height="10" rx="2" />
      <path d="M8 11V7a4 4 0 0 1 8 0v4" />
    </svg>
  );
}

function OnayIkonu() {
  return (
    <svg
      className="katman-ikon"
      width="20"
      height="20"
      viewBox="0 0 24 24"
      fill="none"
      stroke="#32D74B"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <path d="M5 12l5 5L20 7" />
    </svg>
  );
}

export default function App() {
  const kapsayiciRef = useRef(null);
  // Hangi sayfa açık: "Play" ya da "How to play"
  const [sekme, setSekme] = useState("Play");
  // Kaç katman açık: 1 ile başlar
  const [acikSayisi, setAcikSayisi] = useState(1);

  // Can 5 ile başlar, açılan her yeni katmanda 1 azalır.
  const kalanCan = KATMANLAR.length - (acikSayisi - 1);

  // Puan 1000 ile başlar, açılan her yeni katmanda 200 düşer.
  const puan = 1000 - (acikSayisi - 1) * 200;

  // Sıradaki katmanı açar, son katmandan öteye geçmez.
  function katmanAc() {
    if (acikSayisi < KATMANLAR.length) {
      setAcikSayisi(acikSayisi + 1);
    }
  }

  // Bilgisayarda sayfayı kaydırmadan ekrana sığacak orana küçültür.
  useEffect(() => {
    const el = kapsayiciRef.current;
    function sigdir() {
      if (window.innerWidth <= 1100) {
        el.style.transform = "";
        el.style.width = "";
        el.style.marginLeft = "";
        return;
      }
      const ekran = document.documentElement.clientWidth;
      const olcek = Math.min(ekran / 1500, window.innerHeight / el.offsetHeight);
      // İçerik ekranın en fazla %86'sını kaplar, çok geniş de yayılmaz.
      const genislik = Math.max(1344, Math.min((ekran * 0.86) / olcek, 1600));
      el.style.width = genislik + "px";
      el.style.marginLeft = "calc(50% - " + genislik / 2 + "px)";
      el.style.transform = `scale(${olcek})`;
    }
    const gozlemci = new ResizeObserver(sigdir);
    gozlemci.observe(el);
    window.addEventListener("resize", sigdir);
    sigdir();
    return () => {
      gozlemci.disconnect();
      window.removeEventListener("resize", sigdir);
    };
  }, []);

  return (
    <div className="sayfa">
      <div className="kapsayici" ref={kapsayiciRef}>
        <header className="ust-menu">
          <div className="marka">
            <div className="marka-ikon" aria-hidden="true">
              <span style={{ height: 6 }} />
              <span style={{ height: 14 }} />
              <span style={{ height: 20 }} />
              <span style={{ height: 10 }} />
            </div>
            <span className="marka-ad">GuessTheSong</span>
          </div>

          <nav className="sekmeler">
            <button type="button" className="sekme" onClick={() => setSekme("Play")}>
              Play
            </button>
            <button
              type="button"
              className="sekme"
              onClick={() => setSekme("How to play")}
            >
              How to play
            </button>
          </nav>

          <span className="slogan">YOUR DAILY MUSIC BREAK</span>
        </header>

        {sekme === "How to play" ? (
          <NasilOynanir onDon={() => setSekme("Play")} />
        ) : (
          <div className="ana-alan">
            <section className="baslik-alani">
              <div>
                <p className="ustetiket">EVERY LAYER IS A CLUE</p>
                <h1>How many layers will it take?</h1>
                <p className="altyazi">
                  Unlock instruments one by one, listen closely, and guess the song.
                </p>
              </div>
            </section>

            <div className="izgara">
              <section className="panel">
                <div className="panel-ust">
                  <div className="panel-etiket">
                    <span className="sayi">01</span>
                    <span>START WITH THE BEAT</span>
                  </div>
                  <span className="hap">{acikSayisi} of 5 layers open</span>
                </div>

                <h2 className="panel-baslik">One song. Five layers.</h2>
                <p className="altyazi">
                  You’re only hearing the drums. Sound familiar?
                </p>

                <div className="oynatici">
                  <button type="button" className="oynat-dugme" aria-label="Play">
                    <svg width="26" height="26" viewBox="0 0 24 24" fill="#000">
                      <path d="M8 5v14l11-7z" />
                    </svg>
                  </button>

                  <div className="dalga-alani">
                    <div className="dalga">
                      {DALGA.map((h, i) => (
                        <span
                          key={i}
                          className="cubuk"
                          style={{
                            height: h,
                            background: i < YESIL_CUBUK ? "#32D74B" : "#5E5E5E",
                          }}
                        />
                      ))}
                    </div>
                    <div className="zaman">
                      <span>00:00</span>
                      <span>00:15</span>
                    </div>
                  </div>

                  <svg
                    className="ses"
                    width="24"
                    height="24"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="#fff"
                    strokeWidth="1.8"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                  >
                    <path d="M11 5L6 9H2v6h4l5 4V5z" />
                    <path d="M15.5 8.5a5 5 0 0 1 0 7" />
                    <path d="M19 5a9 9 0 0 1 0 14" />
                  </svg>
                </div>

                <div className="katmanlar">
                  {KATMANLAR.map((k, i) => (
                    <div key={k.ad} className={`katman ${i < acikSayisi ? "acik" : ""}`}>
                      {i < acikSayisi ? <OnayIkonu /> : <KilitIkonu />}
                      <span className="katman-ad">{k.ad}</span>
                      <span className="katman-durum">{k.durum}</span>
                    </div>
                  ))}
                </div>

                <div className="ayirac" />

                <div className="tahmin-ust">
                  <h3>What’s your guess?</h3>
                  <span className="kalan">
                    Guesses left: <strong>5</strong>
                  </span>
                </div>

                <div className="tahmin-satir">
                  <div className="girdi-sarmal">
                    <input
                      className="tahmin-girdi"
                      placeholder="Click to choose a song..."
                      readOnly
                    />
                  </div>
                  <button className="gonder-dugme" type="button">
                    Submit guess
                  </button>
                </div>

                <div className="alt-satir">
                  <button className="katman-dugme" type="button" onClick={katmanAc}>
                    Unlock next layer
                  </button>
                  <span className="maliyet">−200 points</span>
                  <button className="atla" type="button">
                    Skip song →
                  </button>
                </div>
              </section>

              <aside className="kenar">
                <div className="puan-karti">
                  <p className="puan-etiket">POINTS UP FOR GRABS</p>
                  <div className="puan-satir">
                    <span className="puan-sayi">{puan.toLocaleString("en-US")}</span>
                    <span className="puan-birim">points</span>
                  </div>
                  <p className="puan-baslik">Fewer clues, more points.</p>
                  <p className="puan-not">Each new layer costs 200 points.</p>
                  <div className="puan-segmentler">
                    {KATMANLAR.map((k, i) => (
                      <span key={k.ad} className={i < kalanCan ? "dolu" : ""} />
                    ))}
                  </div>
                </div>

                <div className="nasil-karti">
                  <h2>Trust your ears.</h2>
                  <p className="altyazi">Get closer one layer at a time.</p>

                  <ol className="adimlar">
                    {ADIMLAR.map((a, i) => (
                      <li key={a.baslik}>
                        <span className="adim-no">{i + 1}</span>
                        <div>
                          <p className="adim-baslik">{a.baslik}</p>
                          <p className="adim-metin">{a.metin}</p>
                        </div>
                      </li>
                    ))}
                  </ol>
                </div>
              </aside>
            </div>

            <footer className="alt-bilgi">
              <span>HEADPHONES ON. LISTEN CLOSELY.</span>
              <span>A new song every day. A new clue in every layer.</span>
            </footer>
          </div>
        )}
      </div>
    </div>
  );
}
