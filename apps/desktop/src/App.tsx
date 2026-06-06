import { useCallback, useEffect, useState } from "react";
import {
  api,
  CardDto,
  DeckCounts,
  DeckDto,
  DeckOptions,
  NoteTypeDto,
  StudyCardDto,
} from "./api";

type View = "home" | "study" | "add" | "browse" | "noteTypes" | "options";

export default function App() {
  const [decks, setDecks] = useState<DeckDto[]>([]);
  const [counts, setCounts] = useState<Record<string, DeckCounts>>({});
  const [selectedDeckId, setSelectedDeckId] = useState<string | null>(null);
  const [view, setView] = useState<View>("home");
  const [noteTypes, setNoteTypes] = useState<NoteTypeDto[]>([]);
  const [studyCard, setStudyCard] = useState<StudyCardDto | null>(null);
  const [showAnswer, setShowAnswer] = useState(false);
  const [newDeckName, setNewDeckName] = useState("");
  const [error, setError] = useState<string | null>(null);

  const refreshDecks = useCallback(async () => {
    const list = await api.listDecks();
    setDecks(list);
    const countMap: Record<string, DeckCounts> = {};
    for (const d of list) {
      countMap[d.id] = await api.getDeckCounts(d.id);
    }
    setCounts(countMap);
    if (!selectedDeckId && list.length > 0) {
      setSelectedDeckId(list[0].id);
    }
  }, [selectedDeckId]);

  const refreshNoteTypes = useCallback(async () => {
    setNoteTypes(await api.listNoteTypes());
  }, []);

  useEffect(() => {
    refreshDecks().catch((e) => setError(String(e)));
    refreshNoteTypes().catch((e) => setError(String(e)));
  }, [refreshDecks, refreshNoteTypes]);

  const selectedDeck = decks.find((d) => d.id === selectedDeckId) ?? null;

  async function handleCreateDeck() {
    if (!newDeckName.trim()) return;
    await api.createDeck(newDeckName.trim());
    setNewDeckName("");
    await refreshDecks();
  }

  async function startStudy() {
    if (!selectedDeckId) return;
    const card = await api.getNextCard(selectedDeckId);
    setStudyCard(card);
    setShowAnswer(false);
    setView("study");
  }

  async function handleAnswer(rating: number) {
    if (!studyCard) return;
    await api.answerCard(studyCard.card.id, rating);
    await refreshDecks();
    if (!selectedDeckId) return;
    const next = await api.getNextCard(selectedDeckId);
    setStudyCard(next);
    setShowAnswer(false);
  }

  return (
    <div className="app">
      <aside className="sidebar">
        <h1>nue</h1>
        <div className="form-row">
          <input
            placeholder="Nowa talia..."
            value={newDeckName}
            onChange={(e) => setNewDeckName(e.target.value)}
            onKeyDown={(e) => e.key === "Enter" && handleCreateDeck()}
          />
          <button onClick={handleCreateDeck} style={{ marginTop: "0.5rem", width: "100%" }}>
            Dodaj talię
          </button>
        </div>
        <ul className="deck-list">
          {decks.map((deck) => (
            <li
              key={deck.id}
              className={`deck-item ${deck.id === selectedDeckId ? "active" : ""}`}
              onClick={() => setSelectedDeckId(deck.id)}
            >
              <span>{deck.name}</span>
              <span className="deck-counts">
                {counts[deck.id]
                  ? `${counts[deck.id].new} / ${counts[deck.id].learning} / ${counts[deck.id].review}`
                  : "—"}
              </span>
            </li>
          ))}
        </ul>
      </aside>

      <main className="main">
        {error && <div className="panel" style={{ color: "#e63946", marginBottom: "1rem" }}>{error}</div>}

        <div className="toolbar">
          <button disabled={!selectedDeck} onClick={() => setView("home")}>Start</button>
          <button disabled={!selectedDeck} onClick={startStudy}>Nauka</button>
          <button disabled={!selectedDeck} onClick={() => setView("add")}>Dodaj notatkę</button>
          <button disabled={!selectedDeck} onClick={() => setView("browse")}>Przeglądaj</button>
          <button onClick={() => setView("noteTypes")}>Typy notatek</button>
          <button disabled={!selectedDeck} onClick={() => setView("options")}>Opcje talii</button>
        </div>

        {!selectedDeck && view !== "noteTypes" && (
          <div className="empty-state panel">
            Utwórz lub wybierz talię, aby rozpocząć.
          </div>
        )}

        {view === "home" && selectedDeck && (
          <HomePanel deck={selectedDeck} counts={counts[selectedDeck.id]} onStudy={startStudy} />
        )}

        {view === "study" && selectedDeck && (
          <StudyPanel
            card={studyCard}
            showAnswer={showAnswer}
            onShowAnswer={() => setShowAnswer(true)}
            onAnswer={handleAnswer}
            onDone={() => setView("home")}
          />
        )}

        {view === "add" && selectedDeck && (
          <AddNotePanel
            deckId={selectedDeck.id}
            noteTypes={noteTypes}
            onSaved={async () => {
              await refreshDecks();
              setView("home");
            }}
            onCreateNoteType={async (name) => {
              await api.createNoteType(name);
              await refreshNoteTypes();
            }}
          />
        )}

        {view === "browse" && selectedDeck && (
          <BrowsePanel deckId={selectedDeck.id} />
        )}

        {view === "noteTypes" && (
          <NoteTypeEditor
            noteTypes={noteTypes}
            onSave={async (nt) => {
              await api.saveNoteType(nt);
              await refreshNoteTypes();
            }}
            onCreate={async (name) => {
              await api.createNoteType(name);
              await refreshNoteTypes();
            }}
          />
        )}

        {view === "options" && selectedDeck && (
          <DeckOptionsPanel
            deck={selectedDeck}
            onSave={async (options) => {
              await api.updateDeckOptions(selectedDeck.id, options);
              await refreshDecks();
            }}
          />
        )}
      </main>
    </div>
  );
}

function HomePanel({
  deck,
  counts,
  onStudy,
}: {
  deck: DeckDto;
  counts?: DeckCounts;
  onStudy: () => void;
}) {
  const total = counts ? counts.new + counts.learning + counts.review : 0;
  return (
    <div className="panel">
      <h2>{deck.name}</h2>
      <p>
        Nowe: {counts?.new ?? 0} · Nauka: {counts?.learning ?? 0} · Powtórki:{" "}
        {counts?.review ?? 0}
      </p>
      {total > 0 ? (
        <button onClick={onStudy}>Rozpocznij naukę ({total})</button>
      ) : (
        <p className="empty-state">Brak fiszek do nauki. Dodaj notatkę.</p>
      )}
    </div>
  );
}

function StudyPanel({
  card,
  showAnswer,
  onShowAnswer,
  onAnswer,
  onDone,
}: {
  card: StudyCardDto | null;
  showAnswer: boolean;
  onShowAnswer: () => void;
  onAnswer: (rating: number) => void;
  onDone: () => void;
}) {
  if (!card) {
    return (
      <div className="panel empty-state">
        <p>Gratulacje — na dziś skończone!</p>
        <button onClick={onDone}>Wróć</button>
      </div>
    );
  }

  return (
    <div className="panel review-card">
      <style>{card.rendered.css}</style>
      <div
        className="card-content"
        dangerouslySetInnerHTML={{
          __html: showAnswer
            ? card.rendered.answer_html
            : card.rendered.question_html,
        }}
      />
      {!showAnswer ? (
        <button onClick={onShowAnswer} style={{ marginTop: "1.5rem" }}>
          Pokaż odpowiedź
        </button>
      ) : (
        <div className="rating-bar">
          <button className="danger" onClick={() => onAnswer(1)}>Again</button>
          <button className="secondary" onClick={() => onAnswer(2)}>Hard</button>
          <button onClick={() => onAnswer(3)}>Good</button>
          <button onClick={() => onAnswer(4)}>Easy</button>
        </div>
      )}
    </div>
  );
}

function AddNotePanel({
  deckId,
  noteTypes,
  onSaved,
  onCreateNoteType,
}: {
  deckId: string;
  noteTypes: NoteTypeDto[];
  onSaved: () => void;
  onCreateNoteType: (name: string) => void;
}) {
  const [noteTypeId, setNoteTypeId] = useState(noteTypes[0]?.id ?? "");
  const [fields, setFields] = useState<string[]>(noteTypes[0]?.fields.map(() => "") ?? []);
  const [newTypeName, setNewTypeName] = useState("");

  useEffect(() => {
    const nt = noteTypes.find((n) => n.id === noteTypeId);
    if (nt) {
      setFields(nt.fields.map(() => ""));
    }
  }, [noteTypeId, noteTypes]);

  const selectedType = noteTypes.find((n) => n.id === noteTypeId);

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    if (!noteTypeId) return;
    await api.addNote(noteTypeId, deckId, fields, []);
    onSaved();
  }

  if (noteTypes.length === 0) {
    return (
      <div className="panel">
        <p>Brak typów notatek.</p>
        <div className="form-row">
          <input
            placeholder="Nazwa typu (np. Basic)"
            value={newTypeName}
            onChange={(e) => setNewTypeName(e.target.value)}
          />
        </div>
        <button onClick={() => onCreateNoteType(newTypeName || "Basic")}>
          Utwórz typ notatki
        </button>
      </div>
    );
  }

  return (
    <form className="panel" onSubmit={handleSubmit}>
      <h2>Dodaj notatkę</h2>
      <div className="form-row">
        <label>Typ notatki</label>
        <select value={noteTypeId} onChange={(e) => setNoteTypeId(e.target.value)}>
          {noteTypes.map((nt) => (
            <option key={nt.id} value={nt.id}>{nt.name}</option>
          ))}
        </select>
      </div>
      {selectedType?.fields.map((field, i) => (
        <div className="form-row" key={field.name}>
          <label>{field.name}</label>
          <textarea
            rows={3}
            value={fields[i] ?? ""}
            onChange={(e) => {
              const next = [...fields];
              next[i] = e.target.value;
              setFields(next);
            }}
          />
        </div>
      ))}
      <button type="submit">Dodaj</button>
    </form>
  );
}

function BrowsePanel({ deckId }: { deckId: string }) {
  const [cards, setCards] = useState<CardDto[]>([]);
  const [stateFilter, setStateFilter] = useState("");

  useEffect(() => {
    api
      .listCards(deckId, stateFilter || undefined)
      .then(setCards)
      .catch(console.error);
  }, [deckId, stateFilter]);

  return (
    <div className="panel">
      <h2>Przeglądarka kart</h2>
      <div className="form-row">
        <select value={stateFilter} onChange={(e) => setStateFilter(e.target.value)}>
          <option value="">Wszystkie stany</option>
          <option value="new">Nowe</option>
          <option value="learning">Nauka</option>
          <option value="review">Powtórki</option>
          <option value="relearning">Ponowna nauka</option>
        </select>
      </div>
      <table>
        <thead>
          <tr>
            <th>ID</th>
            <th>Stan</th>
            <th>Interwał</th>
            <th>Powtórzenia</th>
            <th>Błędy</th>
          </tr>
        </thead>
        <tbody>
          {cards.map((c) => (
            <tr key={c.id}>
              <td>{c.id.slice(0, 8)}…</td>
              <td>{c.state}</td>
              <td>{c.interval}</td>
              <td>{c.reps}</td>
              <td>{c.lapses}</td>
            </tr>
          ))}
        </tbody>
      </table>
      {cards.length === 0 && <p className="empty-state">Brak kart.</p>}
    </div>
  );
}

function NoteTypeEditor({
  noteTypes,
  onSave,
  onCreate,
}: {
  noteTypes: NoteTypeDto[];
  onSave: (nt: NoteTypeDto) => void;
  onCreate: (name: string) => void;
}) {
  const [selectedId, setSelectedId] = useState(noteTypes[0]?.id ?? "");
  const [draft, setDraft] = useState<NoteTypeDto | null>(noteTypes[0] ?? null);
  const [newName, setNewName] = useState("");

  useEffect(() => {
    const nt = noteTypes.find((n) => n.id === selectedId);
    setDraft(nt ? { ...nt, templates: nt.templates.map((t) => ({ ...t })) } : null);
  }, [selectedId, noteTypes]);

  if (noteTypes.length === 0) {
    return (
      <div className="panel">
        <input
          placeholder="Nazwa typu notatki"
          value={newName}
          onChange={(e) => setNewName(e.target.value)}
        />
        <button onClick={() => onCreate(newName || "Basic")} style={{ marginTop: "0.5rem" }}>
          Utwórz
        </button>
      </div>
    );
  }

  if (!draft) return null;

  return (
    <div className="panel">
      <h2>Edytor typów notatek</h2>
      <select value={selectedId} onChange={(e) => setSelectedId(e.target.value)}>
        {noteTypes.map((nt) => (
          <option key={nt.id} value={nt.id}>{nt.name}</option>
        ))}
      </select>

      <div className="form-row" style={{ marginTop: "1rem" }}>
        <label>CSS</label>
        <textarea
          rows={4}
          value={draft.css}
          onChange={(e) => setDraft({ ...draft, css: e.target.value })}
        />
      </div>

      {draft.templates.map((tmpl, ti) => (
        <div key={tmpl.id} style={{ marginTop: "1rem", borderTop: "1px solid #eee", paddingTop: "1rem" }}>
          <h3>{tmpl.name}</h3>
          <div className="form-row">
            <label>Szablon przodu</label>
            <textarea
              rows={3}
              value={tmpl.front}
              onChange={(e) => {
                const templates = [...draft.templates];
                templates[ti] = { ...tmpl, front: e.target.value };
                setDraft({ ...draft, templates });
              }}
            />
          </div>
          <div className="form-row">
            <label>Szablon tyłu</label>
            <textarea
              rows={3}
              value={tmpl.back}
              onChange={(e) => {
                const templates = [...draft.templates];
                templates[ti] = { ...tmpl, back: e.target.value };
                setDraft({ ...draft, templates });
              }}
            />
          </div>
        </div>
      ))}

      <button onClick={() => onSave(draft)} style={{ marginTop: "1rem" }}>
        Zapisz
      </button>
    </div>
  );
}

function DeckOptionsPanel({
  deck,
  onSave,
}: {
  deck: DeckDto;
  onSave: (options: DeckOptions) => void;
}) {
  const [options, setOptions] = useState<DeckOptions>(deck.options);

  useEffect(() => {
    setOptions(deck.options);
  }, [deck]);

  return (
    <form
      className="panel"
      onSubmit={(e) => {
        e.preventDefault();
        onSave(options);
      }}
    >
      <h2>Opcje talii: {deck.name}</h2>
      <div className="form-row">
        <label>Nowe dziennie</label>
        <input
          type="number"
          value={options.new_per_day}
          onChange={(e) =>
            setOptions({ ...options, new_per_day: Number(e.target.value) })
          }
        />
      </div>
      <div className="form-row">
        <label>Powtórki dziennie</label>
        <input
          type="number"
          value={options.reviews_per_day}
          onChange={(e) =>
            setOptions({ ...options, reviews_per_day: Number(e.target.value) })
          }
        />
      </div>
      <div className="form-row">
        <label>Interwał po ukończeniu nauki (dni)</label>
        <input
          type="number"
          value={options.graduating_interval}
          onChange={(e) =>
            setOptions({ ...options, graduating_interval: Number(e.target.value) })
          }
        />
      </div>
      <div className="form-row">
        <label>Początkowy ease</label>
        <input
          type="number"
          step="0.05"
          value={options.starting_ease}
          onChange={(e) =>
            setOptions({ ...options, starting_ease: Number(e.target.value) })
          }
        />
      </div>
      <button type="submit">Zapisz opcje</button>
    </form>
  );
}
