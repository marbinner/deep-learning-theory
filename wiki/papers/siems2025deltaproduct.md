---
type: paper
title: "DeltaProduct: Improving State-Tracking in Linear RNNs via Householder Products"
authors: ["Julien Siems", "Timur Carstensen", "Arber Zela", "Frank Hutter", "Massimiliano Pontil", "Riccardo Grazzi"]
year: 2025
venue: "Advances in Neural Information Processing Systems 38 (NeurIPS 2025)"
arxiv: "2502.10297"
summary: Builds a linear recurrent network whose state transition is a product of generalized Householder matrices taken several steps per token, and proves it solves the word problem of the symmetric group and every regular language.
review: draft
---

## What it shows

- **The architecture** (Section 4). Each token produces, for each of its heads, a key, a value and a coefficient; the state is refined by taking a number of steps of the delta rule per token that grows with the number of heads, so that the transition of the layer is a product of as many generalized Householder matrices. The spectral norm of every transition is at most one, which keeps the recurrence stable.
- **The symmetric group word problem** (Theorem 1). For every $n$ there is a DeltaProduct model that solves the word problem of the symmetric group on $n$ letters, either in one layer with $n-1$ heads, or in three layers with more than one head, or in four layers with one head; the last two need a lookup table in the second-last layer's feed-forward block, of a size that is a function of the last $2m$ tokens and of the position modulo $2m$.
- **Every regular language** (Theorem 2). For every number of heads and every regular language there is a Gated DeltaProduct model with a finite number of layers, depending on the language, that recognizes it; the proof decomposes the automaton with Krohn–Rhodes and uses the gates for the resets.
- **The trade-off is stated and left open** (Section 4.1 and Remark 1). Replacing the Householder matrices by the state-transition matrices of RWKV-7 lets one layer, with as many products as the automaton has states, recognize any regular language of an $n$-state automaton, at the cost of a transition whose spectral norm can exceed one and of an unstable recurrence; whether a continuous parameterization gives both stability and a fixed finite number of layers is left open.
- **The experiments** (Section 5). On the group word problems of the symmetric groups on three, four and five elements and of the alternating group on five elements, DeltaProduct with the extended eigenvalue range extrapolates beyond its training length where DeltaNet with one Householder product per token does not, and the DeltaProduct models fail to learn even the training length when the range is $[0,1]$ (Figures 5 and 12). On language modelling, a DeltaProduct variant with two Householder products per token matches the parameter count of a twelve-head DeltaNet and beats its cross-entropy beyond the training context (Figure 8). The paper's Table 1 is an expressivity comparison of non-diagonal linear recurrent networks on formal language problems, not a measurement. The synthetic experiments show that the number of heads bought reduces the number of layers and the size of the lookup table.

## Limits

- The results are about formal languages and group word problems at finite precision, not about a retrieval task, and not about a state size in bits.
- The constructions use a lookup table in the feed-forward block whose size grows factorially in $n$ for the symmetric group; the paper is explicit that this is part of the construction.
- The proofs of the expressivity results are in the appendix, and the paper's own comparison of the architectures is a table of which problem each can solve in finite precision.
- The first version is of February 2025; the version read here is the one the arXiv record marks as accepted at NeurIPS 2025.