---
type: concept
summary: "The conditions under which transformers can simulate any computation."
home: "[[Expressivity]]"
prerequisites: ["[[Expressivity of transformers]]", "[[Computational power of recurrent networks]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A transformer of the construction of [[liwang2025constantbitsize]] — one decoder layer, one attention head, hardmax attention, a nonstandard relative positional encoding, fixed precision and a fixed number of parameters — can simulate any single-tape Turing machine when its context window grows with the space of the machine and not with its time; the other constructions on this page reach the same power under their own stated conditions.

**Turing completeness of transformers** is the question, classical for recurrent networks and recent for attention models, of what a transformer can compute when its resources are allowed to grow: whether, for every Turing machine, some setting of the architecture reproduces the machine's computation. The results gathered here are expressiveness theorems: they say what some parameters compute, never whether training finds them. The page sits between [[Expressivity of transformers]], which asks what a fixed transformer represents in one pass or in a bounded number of steps, and [[Computational power of recurrent networks]], which carries the same question for recurrent networks to its classical answer.

## Intuition

A single forward pass of a transformer computes its answer in one shot, and [[merrill2024expressive]] report what such a transformer can reach: under standard conjectures in complexity theory, a transformer with no decoding steps cannot recognize all regular languages, and simulating an automaton needs intermediate steps unless $\mathsf{TC}^{0}=\mathsf{NC}^{1}$ (their Sections 1 and 3).

> [!notation]
> - $\mathsf{TC}$ — the class of problems solvable by constant-depth polynomial-size boolean circuits with majority gates; $\mathsf{TC}^{0}$ is the class at depth constant in the input length.
> - $\mathsf{NC}$ — the class of problems solvable by constant-depth polynomial-size boolean circuits of fan-in two; $\mathsf{NC}^{1}$ allows logarithmic depth.

The way out is to make the transformer *iterate*: emit tokens, read them back, emit more. Each decoding step is one more pass over everything the window holds, so the sequence of emitted tokens becomes the tape of a machine — the transformer reads its own past from the window and writes one step of computation per token, one Turing machine step per decoding step in the construction of [[merrill2024expressive]]. What then limits the computation is not the size of the model but what the window can hold: the window is the memory the machine reads and writes, and everything the machine must remember at each step has to fit in it. The surprising content of the recent results is how small that memory needs to be. [[liwang2025constantbitsize]] show that the window only has to hold the *space* the simulated machine uses at one moment, not the length of its computation: a machine that runs for a long time but touches few tape cells is simulated by a small fixed-size model with a window that slides, the oldest token leaving as a new one is emitted. Time is spent in decoding steps, which cost nothing in size; space is spent in window, which is the only resource that must grow. The steps are not free of charge in time, however: the construction of [[liwang2025constantbitsize]] simulates one step of a single-tape machine in `O(s(n))` decoding steps, `O(t(n)·s(n))` steps in all, because its positional encoding is indexed by the assumed space bound `s(n)` — the source lists this dependence and the open question of whether a standard positional encoding would do among its limitations (Section 4).

## The smallest model that shows it

The construction of [[liwang2025constantbitsize]] reaches full Turing power with a constant bit-size: one decoder layer, one attention head, hardmax attention, ReLU feed-forward networks, no layer normalization, a fixed number of parameters in a fixed number of bits, and a relative positional encoding that is the only part that changes when the window grows. The transformer simulates a Post machine — an automaton with a queue — whose queue of at most `s(n)` symbols is exactly the context window: the vocabulary carries a tape symbol together with the machine's state, one layer and one head retrieve the oldest token and the current state, and the feed-forward network writes the machine's transition as the next token. The construction of [[qiu2025ask]] is another small universal model, aimed at prompting rather than at bit-size: a single finite-size decoder-only transformer, fixed for every task, executes in its chain-of-thought the instruction sequence of a two-tape Post-Turing machine held in a finite prompt, over a 23-token alphabet, with the answer read out of the generation.

## Formal statement

The constructions below, the first two of them one construction read two ways: the paper proves Theorem 1 by combining the upper bound of its Theorem 3 with the construction of its Theorem 4, so the simulation of any machine and the complexity class it characterizes are the same result stated as a simulation and as an equality.

![[A constant bit-size transformer simulates any Turing machine]]

![[Constant bit-size transformers with a polynomial window recognize exactly PSPACE]]

The other three relax the setting: a single model for every task under prompting, a step-for-step simulation at log precision, and a released model driven by a system prompt.

![[A single finite-size transformer computes every computable function under prompting]]

![[A transformer with intermediate decoding steps simulates a Turing machine step for step]]

![[A released language model simulates a universal Lag system under extended autoregressive decoding]]

## Evidence and limits

Every result here is an expressiveness theorem about an idealized architecture, and the idealizations are the ones each source states. The constant bit-size construction of [[liwang2025constantbitsize]] uses hardmax attention — an abstraction of softmax that keeps the attention distribution one-hot, which is what holds the precision constant — and a nonstandard relative positional encoding that depends on the assumed space bound; whether standard encodings or softmax attention preserve the result is left open, and so is whether standard training learns the behavior (Section 4). The simulation costs `O(t(n)·s(n))` decoding steps, which the source calls potentially prohibitive. The construction of [[qiu2025ask]] also uses hardmax attention, exact arithmetic (its footnote to Theorem 3.1) and an unbounded context window, and its own concluding remarks (Appendix D) call the long chain-of-thoughts and the hardmax a limitation. [[merrill2024expressive]] state their construction needs strict causal saturated attention, projected pre-norm, and log precision — values carrying `O(log(n + t(n)))` bits, not constant bits — and their results say nothing about learnability (Section 5). [[schuurmans2024autoregressive]] verify their result on one released model, gemini-1.5-pro-001, under extended autoregressive greedy decoding: the demonstration enumerates the 2027 rule applications of a universal Lag system rather than running an end-to-end computation, and the step from "applies every rule" to "computes any computable function" goes through the Church-Turing thesis, which the paper states as its basis; the paper expects the same of almost all released models but has verified it on this one (Section 10). The simulation is also not of a Turing machine directly: Section 6 proves that any Turing machine is simulated by a restricted `(2,2)`-Lag system, whose rules emit one or two symbols, and Corollary 9 shows a restricted `(N,1)`-Lag system — one emitted symbol per step — is not Turing universal at all, so the universality rests on the extended decoding that appends every emitted token to the context. Taken together, the five papers say nothing about what a trained model does on natural language: none of the four construction results says that a trained transformer learns to compute this way, and [[schuurmans2024autoregressive]] is about one trained model, gemini-1.5-pro-001, under one decoding procedure.

## Relation to other ideas

- [[Expressivity of transformers]] is the sibling page: what a transformer computes in a bounded number of steps, and the limits set by depth and precision. [[merrill2024expressive]] frames its own results against that side: intermediate decoding steps extend the formal power of transformers "well beyond previously known upper bounds, such as $\mathsf{TC}^{0}$ circuits and `FO(M)` logic, on transformers without intermediate decoding" (its Section 5).
- [[Chain-of-thought expressivity]] measures the same dial — intermediate tokens — by the class of problems a given step budget solves; Turing completeness is the limit of that budget going to infinity. [[Chain of thought]] is the decoding procedure all of them use.
- [[Computational power of recurrent networks]] is the classical analogue: under real-time computation with bounded precision a recurrent network is an automaton — a finite-state machine, or a counter machine if its cell state can count — and only with unbounded precision and unbounded time does it become a Turing machine. Of the results above the precision conditions differ: [[liwang2025constantbitsize]] holds the parameters at a constant number of bits, while [[merrill2024expressive]] and [[qiu2025ask]] allow the precision to grow logarithmically, $O(\log(n+t(n)))$ bits. None of the three compares its memory with a recurrent network's state; the comparison of the two architectures is left to that page and its own sources.
- [[In-context learning]]: the prompting result of [[qiu2025ask]] puts a formal description of the computed function in the prompt, which the transformer executes as instructions (Section 3.1); the paper's work is about expressive power rather than learnability (Appendix D).
- [[Turing-machine simulation]] is the property the results above establish for transformers; [[Intermediate decoding steps]] and [[Transformer of constant bit size]] are the conditions on the architecture that each result needs.