---
type: paper
title: "Towards a Theoretical Understanding of the 'Reversal Curse' via Training Dynamics"
authors: [Hanlin Zhu, Baihe Huang, Shaolun Zhang, Michael Jordan, Jiantao Jiao, Yuandong Tian, Stuart Russell]
year: 2024
venue: "NeurIPS 2024"
arxiv: "2405.04669"
summary: Analyzes the reversal curse through the training dynamics of gradient descent on a bilinear model and a one-layer transformer, showing the forward weight grows while the reverse weight does not.
aliases: ["Zhu et al. 2024"]
review: draft
---

## What it shows

- Studies the reversal curse on three-token sentences $\texttt{A}\to\texttt{B}$ and $\texttt{B}\leftarrow\texttt{A}$ with two models: a bilinear model that is a simplification of a one-layer transformer, and one-layer transformers (Sections 3 and 4).
- Proves for the bilinear model that under gradient flow with small initialization, the weight from the contextual token to the next token grows while the reverse weight does not, so the forward direction is learned nearly perfectly while the reverse direction stays near random (Theorems 1 and 2, Section 3; formal Theorems 5 and 6, Appendix B).
- Proves for one-layer transformers under stated assumptions that the same weight asymmetry arises, so the training direction is learned to near probability one while the reversed test direction stays at probability at most $1/M$ (Theorem 3, Section 4.1, proved in Appendix C.1.3).

> [!notation]
> - $M$ — the size of the vocabulary, written `$\mathcal{V}=[M]$` in the source.
- Shows by a theorem that a one-layer transformer trained on $\texttt{A}\to\texttt{B}$ and $\texttt{B}\to\texttt{C}$ separately cannot directly deduce $\texttt{A}\leadsto\texttt{C}$, which is the necessity of chain-of-thought for two-step reasoning, and names intransitivity of the trained weights as its cause (Theorem 4, Section 4.2; formal Theorem 7, Appendix C.2).
- Validates the theory on multi-layer transformers: during training the next-token probability of training data grows while that of the reversed validation data stays the same or decreases (Section 5).

## Limits

The theorems are for simplified settings: a bilinear model and one-layer transformers with assumptions on the data and initialization; the paper says the multi-layer experiments are validation, not proof. The analysis is of gradient-based training dynamics, so it does not cover other training procedures or objectives.