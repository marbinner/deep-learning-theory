---
type: paper
title: "Autoregressive Large Language Models are Computationally Universal"
authors: [Dale Schuurmans, Hanjun Dai, Francesco Zanini]
year: 2024
arxiv: "2410.03170"
summary: "Autoregressive decoding with an advancing context window realizes a Lag system, and a system prompt drives gemini-1.5-pro-001 to apply each of the 2027 rules of a universal Lag system."
review: draft
---

## What it shows

- Autoregressive decoding, generalized so that emitted tokens are appended to the end of the sequence as the context window advances, corresponds to a restricted form of Lag system, a classical model of computation (Section 2, Proposition 1).
- Any Turing machine can be simulated by a restricted Lag system with context length 2 (Theorem 7, Section 6); applying its algorithm to a specific universal Turing machine `U_{15,2}` gives a universal Lag system with 2027 production rules over an alphabet of 262 symbols (Theorem 11, Section 7).
- Theorem 13 (Section 8): for any input string, gemini-1.5-pro-001 with extended autoregressive greedy decoding, a single system prompt and a sliding window of length 2 simulates the execution of the universal Lag system on that input. The proof is an enumeration of the 2027 cases: each rule's input is given to the model and its response verified to be the rule's output.
- The paper concludes that, by the Church-Turing thesis, the released model under this decoding procedure is a general purpose computer (Sections 8 and 10).

## Limits

- The demonstration is one model, gemini-1.5-pro-001, under one system prompt and greedy decoding with fixed seeds; the paper says it expects the same of almost all released models but has not verified it on others (Section 10).
- The verification enumerates the 2027 production rules; it does not test arbitrary longer computations end to end, and the paper's claim rests on the Church-Turing thesis that the Lag system captures every computation.
- The decoding procedure is a generalization of autoregressive decoding: the context window advances as tokens are emitted, which standard bounded-window serving does not do.
- No statement about training: the result concerns what the released model computes under the procedure, not how it was learned. The paper's own closing conjecture — that a randomly initialized language model is already a universal computer — is labeled conjecture and not proved.
