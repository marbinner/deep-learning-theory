---
type: concept
summary: "Recurrent networks as automata and, with idealized precision, as Turing machines."
home:
  - "[[Architectures]]"
  - "[[Expressivity]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Under real-time computation with bounded precision a recurrent network is an automaton — a finite-state machine, or a counter machine if its cell state can count — and only with unbounded precision and unbounded computation does it become a Turing machine; what training finds can be weaker than either.

**Computational power of recurrent networks** is the class of languages and functions a recurrent network can compute under a stated model of precision and time. The question is not whether a network can fit a finite sample, but what it can represent and recognize in the limit. The answers split along two idealizations. With a real-time clock and a state of bounded precision, the network is a finite automaton or, for an architecture whose cell state can grow, a counter machine ([[merrill2019sequential]], Sections 2 and 3). With rational weights, no bound on precision and unbounded time, a recurrent network can simulate an arbitrary Turing machine ([[weiss2018practical]], Section 1). Between the two lies the empirical question of what training finds, which the large benchmark of [[deletang2023neural]] measures and the small counting experiments of [[weiss2018practical]] probe.

## Intuition

The state is the memory. A recurrent network reads one symbol at a time and carries a state vector from step to step, so everything it can remember about the past is in that vector. If the vector can take only finitely many values, the network is a finite automaton: the number of configurations is a constant, and the languages it accepts are regular ([[merrill2019sequential]], Theorems 3.1 and 3.2). If a component of the state can grow without bound, the network can count, and it can recognize languages that no finite automaton recognizes, such as a string of one symbol followed by the same number of another ([[merrill2019sequential]], Section 3.2, using the construction of [[weiss2018practical]], Section 4).

Precision is the other axis. A finite-precision state cannot hold an arbitrary amount of information, so the asymptotic characterization is an upper bound on what the network can do. A rational-valued state has no such bound: the classical construction relies on infinite precision in the states and implements a binary stack ([[weiss2018practical]], Section 1). The first three results fix real time and bounded precision and compare architectures; the Turing result drops both. What a network can represent is also not what training finds: the empirical studies train small and large networks on formal languages and measure how far the learned solution extrapolates ([[weiss2018practical]], Section 5; [[deletang2023neural]], Section 5).

## The smallest model that shows it

Take a simple recurrent network, an Elman network with $k$ units and a $\tanh$ activation, and read it in real time with bounded precision. In the asymptotic limit each unit approaches $-1$ or $1$, so the whole state has at most $2^{k}$ configurations, a constant that does not grow with the input length ([[merrill2019sequential]], Theorem 3.1). The network is therefore a finite automaton, and the languages it accepts are exactly the regular languages ([[merrill2019sequential]], Theorem 3.2).

The smallest change that adds memory is the additive cell state of an LSTM. Its update adds a gated input to a gated copy of the previous cell state, so a cell can be incremented and decremented, and the number of configurations it can reach is bounded by a polynomial in the input length rather than by a constant ([[merrill2019sequential]], Theorem 3.3). That is enough to count: the two-block language of strings with equal numbers of two symbols is the task on which the paper separates them, and a 10-dimensional LSTM trained on it generalizes beyond its training lengths, while a GRU of the same size generalizes far less far and stops accepting the two-block language for $n>198$ ([[weiss2018practical]], Section 5). The same paper shows where the difference lies: the LSTM designates dimensions of its cell state as counters, while the GRU's update ties the gate to its complement, which keeps its state between $-1$ and $1$ and precludes unbounded counting with finite precision ([[weiss2018practical]], Section 4).

## Formal statement

The results below are about language acceptance, not about a training run. The first three are stated under the asymptotic definition of [[merrill2019sequential]]: the network reads one symbol per step, its state has bounded precision, and its weights are scaled to infinity. The fourth is the classical Turing-completeness construction for rational weights, infinite precision and unbounded time. The last two are empirical findings on trained networks.

**Finite state.** The first result characterizes the simplest recurrent architecture ([[merrill2019sequential]], Theorem 3.2):

![[Simple recurrent networks recognize exactly the regular languages]]

The theorem is an equality, not only an upper bound: every regular language is accepted by some simple recurrent network, and every language such a network accepts is regular. The source proves the upper bound from the constant state complexity and the lower bound by a construction for an arbitrary regular language ([[merrill2019sequential]], Theorem 3.2 and Lemma B.1).

**Counter memory.** The LSTM escapes the finite-state bound because its cell state can hold a count that grows with the input length ([[merrill2019sequential]], Theorem 3.3):

![[Long short-term memory networks have unbounded counter state]]

The state complexity is an upper bound on the number of configurations, not a lower bound on the languages recognized. It says that an LSTM can hold a count that grows with the input, which is what the counting construction of [[weiss2018practical]] uses.

**The limit of the LSTM.** The same memory is still limited ([[merrill2019sequential]], Theorem 3.4):

![[Long short-term memory networks cannot recognize a word followed by its reverse]]

The language $w\#w^{R}$, a word followed by a separator and the reverse of the word, is deterministic context-free. An LSTM cannot recognize it, so the languages it accepts do not include all context-free languages ([[merrill2019sequential]], Theorem 3.4).

**Unbounded precision.** The Turing-machine result is a different idealization ([[weiss2018practical]], Section 1):

![[A rational-weight Elman network can simulate a Turing machine]]

The result says that an Elman network with rational weights and infinite precision can simulate a Turing machine ([[weiss2018practical]], Section 1). It is an existence result about the parameters, not a statement about training, and it needs rational weights and infinite precision in its states.

**What training finds.** The empirical results measure how far a trained network's solution extrapolates ([[weiss2018practical]], Section 5; [[deletang2023neural]], Section 5.1):

![[Finite-precision LSTMs learn to count beyond their training range]]

![[Recurrent networks fail to generalize to longer sequences on non-regular tasks]]

The first finding is on two counting languages and small networks ([[weiss2018practical]], Section 5); the second is a benchmark of 20,910 models on 15 tasks across the Chomsky hierarchy ([[deletang2023neural]], Section 5.1). Both train on a range of lengths and test on longer strings.

## Evidence and limits

The theorems are asymptotic. [[merrill2019sequential]] scales the weights to infinity, fixes a real-time clock and bounds the precision; the characterizations are about the limit, not about a finite trained network (Section 2). The paper itself reports that trained networks can learn strategies the asymptotic definition does not allow, and that its experiments show cases where the prediction and the trained behavior differ (Section 6). The Turing result that [[weiss2018practical]] Section 1 reports from Siegelmann and Sontag (1992) is an existence result about the parameters: some rational-weight, infinite-precision parameters simulate a machine; gradient descent finding them is another question, and the result does not apply to a finite-precision network.

The empirical evidence is narrower than the theorems. [[weiss2018practical]] trains 10-dimensional one-layer LSTMs and GRUs on two counting languages, up to block length 100 for the two-block language and 50 for the three-block language, and finds that the LSTM generalizes further but is not perfect: beyond block length 256 on the two-block language it accumulates a deviation and misclassifies (Section 5). [[deletang2023neural]] trains 20,910 models on 15 tasks, with a training range of 40 symbols and tests up to 500, and finds that plain RNNs solve regular tasks but fail on non-regular ones, while LSTMs solve some counting tasks and stack- or tape-augmented networks generalize further (Section 5.1). The match between architecture and Chomsky level is not perfect, as the paper says: some architectures cannot solve tasks at their supposed level — the Stack-RNN cannot solve Solve Equation (DCF), and the Tape-RNN cannot solve Binary Multiplication and Compute Sqrt (CS) — and some show non-trivial performance beyond their supposed level, such as the Stack-RNN on Bucket Sort (CS). The score is a maximum over seeds and learning rates, so it measures whether a solution can be found, not the average run (Section 4).

[[merrill2019sequential]] reports that with a language-modeling objective and two hidden units, every architecture, including the simple recurrent network and the GRU, solves $a^{n}b^{n}c$ over the tested range, where [[weiss2018practical]] reports that a trained GRU does not accept a counter language; Merrill conjectures that the difference is the objective and not the memory (Section 6.1).

What the page does not show: no result here says that a trained finite-precision network is Turing complete ([[weiss2018practical]], Section 1), and no result here says that every recurrent network is finite-state. The finite-state result is about the simple recurrent network ([[merrill2019sequential]], Theorem 3.2); the LSTM is strictly more powerful, and the result for $w\#w^{R}$ is an upper bound on the LSTM, not on every architecture with a growing state. The learnability of the automata — whether gradient descent finds the parameters that the constructions exhibit — is not settled by these results.

## Relation to other ideas

- [[Expressivity of transformers]] is the sibling question for a different architecture: what a transformer computes without intermediate tokens, and what changes when it emits them ([[Chain-of-thought expressivity]]). A recurrent network carries its state at every step instead.
- [[Recurrent networks]] is the architecture page: the update equations, the gating, and the variants whose power this page compares ([[merrill2019sequential]], Section 3).
- [[Universal approximation theorem]] is a different notion of power. It says that a network can approximate continuous functions on a compact domain; the question of which languages a network recognizes with a bounded state is a different one.
- [[Chaos in recurrent networks]] concerns the dynamics of random recurrent networks as the weight scale grows, not the class of languages a network computes.
- [[Turing-machine simulation]] and [[Finite-state computation]] are the two ends of the spectrum this page describes; [[Unbounded counter memory]] is the intermediate case that the LSTM realizes.
