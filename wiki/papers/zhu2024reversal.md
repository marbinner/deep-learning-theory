---
type: paper
title: "Towards a Theoretical Understanding of the 'Reversal Curse' via Training Dynamics"
authors: [Hanlin Zhu, Baihe Huang, Shaolun Zhang, Michael I. Jordan, Jiantao Jiao, Yuandong Tian, Stuart Russell]
year: 2024
venue: "NeurIPS 2024"
arxiv: "2405.04669"
summary: Analyzes the reversal curse with the training dynamics of gradient descent on a bilinear model and a one-layer transformer, showing that the weight from A to B grows while the reverse weight does not, and that chain-of-thought can fix it.
aliases: ["Zhu et al. 2024"]
review: draft
---

## What it shows

- Studies the reversal curse on three-token sentences $\texttt{A}\to\texttt{B}$ and $\texttt{B}\leftarrow\texttt{A}$ with two models: a bilinear model that is a simplification of a one-layer transformer, and one-layer transformers (Sections 3 and 4).
- Proves for the bilinear model that under gradient flow with small initialization, the weight from the contextual token to the next token grows while the reverse weight does not, so the forward direction is learned nearly perfectly while the reverse direction stays near random (Theorem 1, Section 3; formal Theorem 5, Appendix B).
- Proves for one-layer transformers under stated assumptions that the same weight asymmetry arises, giving a lower bound on the reversal loss that stays bounded away from zero (Theorems 2 and 3, Section 4.1; formal Theorems 6 and 7, Appendix B).
- Shows that chain-of-thought — generating intermediate tokens before the answer — changes the training dynamics so that the reverse direction can be learned, and states this as a theorem for the bilinear model (Theorem 4, Section 4.2).
- Validates the theory on multi-layer transformers: during training the next-token probability of training data grows while that of the reversed validation data stays the same or decreases (Section 5).

## Limits

The theorems are for simplified settings: a bilinear model and one-layer transformers with assumptions on the data and initialization; the paper says the multi-layer experiments are validation, not proof. The analysis is of gradient-based training dynamics, so it does not cover other training procedures or objectives.