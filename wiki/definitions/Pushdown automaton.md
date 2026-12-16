---
type: definition
kind: object
summary: A machine with a finite set of states, a stack and a fixed transition rule that reads a word one symbol at a time; the languages it recognizes are exactly the context-free ones.
source: "[[thiemann2016partial]]"
locator: "Definition 2"
uses: ["[[Formal language]]"]
review: draft
---

A (nondeterministic) **pushdown automaton** is a tuple of a finite set of states, an input alphabet, a pushdown alphabet, a transition relation, an initial state and a bottom stack symbol: at each step it reads one input symbol or $\varepsilon$, replaces the top symbol of the stack by a finite string and moves to a new state. It accepts the word when the input is consumed and the stack is empty. The languages the pushdown automata accept are exactly the languages the context-free grammars generate, the second level of the [[Chomsky hierarchy]].

```quote
A (nondeterministic) pushdown automaton (PDA) is a tuple $\mathcal{P}=(Q,\Sigma,\Gamma,\delta,q_{0},Z_{0})$ where $Q$ is a finite set of states, $\Sigma$ the input alphabet, $\Gamma$ the pushdown alphabet (a finite set), $\delta\subseteq Q\times(\Sigma\cup\{\varepsilon\})\times\Gamma\times Q\times\Gamma^{*}$ is the transition relation, $q_{0}\in Q$ is the initial state, $Z_{0}\in\Gamma$ is the bottom symbol. [...] The language of the PDA is $\mathcal{L}(\mathcal{P})=\{v\in\Sigma^{*}\mid\exists q\in Q:(q_{0},v,Z_{0})\vdash^{\star}(q,\varepsilon,\varepsilon)\}$.
```

> [!notation]
> - $Q$ — the finite set of states of the automaton.
> - $\Gamma$ — the pushdown alphabet: the finite set of symbols the stack is written over.
> - $Z_{0}$ — the bottom-of-stack symbol.
> - $\varepsilon$ — the empty word: the input symbol read when the stack's top is rewritten without consuming input; the source writes `\varepsilon`.

## Remarks

- The definition is the source's Definition 2, for the nondeterministic pushdown automaton. [[deletang2023neural]] pairs the pushdown automaton with the context-free grammar in Table 1, with memory "an infinite stack (only top entry accessible)", and Section 3 says the PDA "additionally ha[s] access to an external memory structure".
- The stack gives the machine unbounded memory, but the memory is last-in, first-out: a symbol can be reached only after the symbols pushed over it are popped. This is what lets a pushdown automaton check that a block of one symbol matches a block of another one for one — the language $\{0^{k}1^{k}~|~k>0\}$ — while a finite automaton cannot, as the [[Pumping lemma for regular languages]] shows.
- The source's Table 1 places the (real-time) counter languages — recognized by finite automata with one or more counters — properly between the regular and the context-sensitive languages, and [[merrill2019sequential]] shows that the languages an LSTM accepts lie in the real-time log-space languages, which excludes the deterministic context-free language $w\#w^{R}$; the source places the LSTM's asymptotic expressiveness between the general and the simplified counter languages without placing it at a level of the hierarchy ([[Long short-term memory networks have unbounded counter state]]).
- The recurrent networks of this wiki are measured against this level: [[Recurrent networks fail to generalize to longer sequences on non-regular tasks]] measures what trained networks reach of the levels above.