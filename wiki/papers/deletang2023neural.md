---
type: paper
title: "Neural Networks and the Chomsky Hierarchy"
authors: ["Grégoire Delétang", "Anian Ruoss", "Jordi Grau-Moya", "Tim Genewein", "Li Kevin Wenliang", "Elliot Catt", "Chris Cundy", "Marcus Hutter", "Shane Legg", "Joel Veness", "Pedro A. Ortega"]
year: 2023
venue: "International Conference on Learning Representations (ICLR 2023)"
arxiv: "2207.02098"
summary: Trains 20,910 models on 15 sequence tasks across the Chomsky hierarchy and finds that RNNs and transformers fail on non-regular tasks while memory-augmented networks generalize further.
review: draft
---

## What it shows

The paper trains RNNs, LSTMs, transformers and memory-augmented recurrent networks (Stack-RNN, Tape-RNN) on sequence transduction tasks placed at the regular, deterministic context-free and context-sensitive levels of the Chomsky hierarchy, with a training range of 40 symbols and tests on lengths up to 500 symbols (Section 4).

- RNNs solve tasks up to the regular level; Stack-RNNs solve deterministic context-free tasks; Tape-RNNs solve context-sensitive tasks, with exceptions the paper names (Section 5.1, Table 2).
- RNNs and transformers fail to generalize on non-regular tasks, even with enough capacity to fit the training data (Abstract, Section 5.1).
- LSTMs can solve regular and counting tasks, including a context-sensitive task, but the paper notes that finding a counting solution by gradient descent is harder than using a stack or a tape (Section 5.3).
- Increasing data or model size does not lift the failure on the tasks where an architecture does not generalize (Appendix B.8).

## Limits

The experiments are on synthetic sequence-transduction tasks with a fixed training range and a finite maximum test length; success is measured by extrapolation to longer sequences, not by a proof that the architecture cannot represent the language. The paper reports maximum scores over seeds and learning rates, and the match between architecture and Chomsky level is not perfect, as the paper says. The results are about the architectures and training protocol it tried, not about all recurrent networks.
