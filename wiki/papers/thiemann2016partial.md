---
type: paper
title: "Partial Derivatives for Context-Free Languages: From $\\mu$-Regular Expressions to Pushdown Automata"
authors: ["Peter Thiemann"]
year: 2016
venue: "Foundations of Software Science and Computation Structures (FoSSaCS 2017)"
arxiv: "1610.06832"
summary: Extends Antimirov's partial derivatives from regular expressions to context-free languages via a least fixed point operator, and builds nondeterministic pushdown automata that recognize the languages the expressions denote.
review: draft
---

## What it shows

- The paper extends Antimirov's partial derivatives to $\mu$-regular expressions: regular expressions extended with a least fixed point operator whose scope reaches context-free languages (Definition 3).
- It defines the nondeterministic pushdown automaton (Definition 2) as a tuple $\mathcal{P}=(Q,\Sigma,\Gamma,\delta,q_{0},Z_{0})$ with a finite set of states, an input alphabet, a pushdown alphabet, a transition relation that reads one input symbol or $\varepsilon$ and rewrites the top of the stack by a finite string, an initial state and a bottom symbol, and states the stepping relation on configurations and the language the automaton recognizes.
- It constructs pushdown automata that recognize the languages the $\mu$-regular expressions denote, and proves the correctness of the construction.

> [!notation]
> - $\mu$ — the least fixed point operator the paper adds to regular expressions.
> - $\mathcal{P}$ — a pushdown automaton, as the paper's Definition 2 writes it.
> - $Q$ — the finite set of states of a pushdown automaton.
> - $\Gamma$ — the pushdown alphabet of a pushdown automaton.
> - $\delta$ — the transition relation of a pushdown automaton.
> - $q_{0}$ — the initial state of a pushdown automaton.
> - $q$ — a state of the automaton, an element of $Q$.
> - $Z_{0}$ — the bottom-of-stack symbol of a pushdown automaton.
> - $\varepsilon$ — the empty word.

## Limits

- The paper is about the derivatives and the construction of the automata; it does not compare its automata with neural sequence models or measure what any trained model learns.
- The pushdown automaton is the nondeterministic one; the paper does not treat deterministic pushdown automata.