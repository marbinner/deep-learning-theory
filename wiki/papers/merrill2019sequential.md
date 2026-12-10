---
type: paper
title: "Sequential Neural Networks as Automata"
authors: ["William Merrill"]
year: 2019
venue: "Proceedings of the Workshop on Deep Learning and Formal Languages: Building Bridges"
arxiv: "1906.01615"
doi: "10.18653/v1/w19-3901"
summary: Defines real-time bounded-precision language acceptance for sequential networks and characterizes the languages accepted by simple recurrent networks, LSTMs, GRUs, attention and convolutional networks.
review: draft
---

## What it shows

The paper fixes a notion of asymptotic language acceptance for a network that reads one symbol per step with $O(\log n)$ bits of state on inputs of length $n$, and measures the memory of a network by the number of configurations its state can take. Under that definition:

- A simple recurrent network (an Elman network with a $\tanh$ activation) has $O(1)$ state complexity and accepts exactly the regular languages (Theorems 3.1 and 3.2).
- An LSTM cell state has state complexity $O(n^{k})$ for $k$ cells, so an LSTM behaves like a counter machine (Theorem 3.3); its languages are contained in the real-time log-space languages, and it cannot recognize the deterministic context-free language $w\#w^{R}$ (Theorem 3.4).
- A GRU accepts exactly the regular languages, like a simple recurrent network (Theorem 3.5).
- Attention and convolutional networks are placed in the same hierarchy (Sections 4 and 5).

The paper also reports experiments on counting and reversing with continuous activations learned by gradient descent, and finds cases where the asymptotic prediction and the trained network differ (Section 6).

## Limits

The characterization is asymptotic: weights are scaled without bound, the network is real-time, and its state has bounded precision. The paper states that real networks can learn strategies the definition does not allow, and that the experiments show a gap between the asymptotic prediction and trained behavior. The results are about language acceptance, not about what training finds.
