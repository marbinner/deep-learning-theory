---
type: paper
title: "On the Practical Computational Power of Finite Precision RNNs for Language Recognition"
authors: ["Gail Weiss", "Yoav Goldberg", "Eran Yahav"]
year: 2018
venue: "Proceedings of the 56th Annual Meeting of the Association for Computational Linguistics (Volume 2: Short Papers)"
arxiv: "1805.04908"
doi: "10.18653/v1/p18-2117"
summary: Shows that finite-precision, input-bound LSTMs and ReLU RNNs can implement unbounded counting and are strictly stronger than GRUs and tanh RNNs, and that trained LSTMs learn the counting mechanism.
review: draft
---

## What it shows

The paper considers input-bound finite-precision RNNs, which read one symbol per step and hold a finite-precision state, and compares four architectures:

- An LSTM can use dimensions of its cell state as counters, so it can implement a simplified $k$-counter machine and is at least as strong as that machine (Section 4).
- A ReLU RNN can also count, by representing a counter in two dimensions (Section 4).
- A GRU and a tanh simple recurrent network cannot implement unbounded counting with finite precision, so they remain finite-state (Section 4).
- In experiments on the two-block and three-block counting languages, a 10-dimensional one-layer LSTM trained up to 100 or 50 symbols generalizes to longer strings, while a GRU of the same size does not, and the LSTM's cell state shows the counting dimensions (Section 5).

## Limits

The constructions are for a restricted model of computation: input-bound, finite precision, and one pass over the input. The experiments are on two counting languages with small networks, and the LSTM's counting is imperfect at large lengths; the paper reports where it starts to fail. The paper does not claim that every trained LSTM learns to count, nor that the counting mechanism is the only way an LSTM can use its state.
