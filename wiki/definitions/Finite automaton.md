---
type: definition
kind: object
summary: A machine with a finite set of states that reads a word one symbol at a time and accepts or rejects it; its accepted languages are exactly the regular ones.
source: "[[deletang2023neural]]"
locator: "Section 3, Recognizing a language"
uses: ["[[Formal language]]"]
review: draft
---

A **finite automaton** is a machine with finitely many states that reads the symbols of a word one at a time and moves from state to state by a fixed rule, and accepts the word when it ends in one of its accepting states. The languages it accepts are the regular languages, the bottom level of the [[Chomsky hierarchy]].

```quote
For example, a (deterministic) finite-state automaton finite-state automaton (FSA) can be defined as a 5-tuple $(Q,\Sigma,\delta,q_{0},F)$, consisting of a finite set of states $Q$, the finite alphabet $\Sigma$, a transition function $\delta:Q\times\Sigma\rightarrow Q$, an initial state $q_{0}\in Q$, and a set of accept states $F\subseteq Q$.
```

> [!notation]
> - $Q$ — the finite set of states of the automaton. (The source also writes $Q$ for a set of questions; here it is the state set.)

## Remarks

- The quote is from the source; the source's text repeats the words "finite-state automaton" twice, as written above. The source writes the alphabet as `\Sigma`, and the quote keeps the source's symbols. (The wiki's own convention, written the alphabet $\mathcal{A}$, is [[Formal language]]'s.)
- The state after reading a prefix is a function of the prefix alone: the machine's whole memory of the past is which state it is in, and there are finitely many of those. A language that requires the machine to remember an amount of information that grows with the input length — a count, as the language $\{0^{k}1^{k}~|~k>0\}$ does — is outside what any finite automaton accepts. This is the content of the [[Pumping lemma for regular languages]], and it is what the finite-state results for sequence models measure: a network whose state has a number of configurations bounded by a constant computes in [[Finite-state computation]], and its languages are then regular ([[Simple recurrent networks recognize exactly the regular languages]]). Parity, by contrast, is regular: a two-state finite automaton recognizes it ([[hahn2020theoretical]], Section 4).
- A finite automaton reads the word once, from the first symbol to the last, with one state update per symbol. This is the [[Real-time recurrent computation]] of the automata characterizations of sequence models.