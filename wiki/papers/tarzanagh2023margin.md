---
type: paper
title: "Max-Margin Token Selection in Attention Mechanism"
authors: [Davoud Ataee Tarzanagh, Yingcong Li, Xuechen Zhang, Samet Oymak]
year: 2023
venue: "Advances in Neural Information Processing Systems 36"
arxiv: "2306.13596"
doi: 10.52202/075280-2096
summary: "Connects gradient descent on a tunable-token attention model to attention max-margin problems: the path converges to a locally-optimal direction, globally only from one sequence, and experiments measure convergence as dimension grows."
review: draft
---

## What it shows

- On the attention model with a fixed key matrix and a tunable token, under a strictly decreasing loss whose derivative is Lipschitz and bounded on bounded intervals (its Assumption A) and a step size $\eta \le 1/L_p$, gradient descent on the tunable token diverges in norm from any starting point, and its direction converges to the max-margin solution of the attention SVM problem of a set of locally-optimal tokens when the cone around that direction has no stationary point (Theorem 3); under equal scores of the non-optimal tokens the direction converges to the globally-optimal max-margin direction for one sequence only (Theorem 2).
- Theorem 4 shows that, for a direction that is not a max-margin direction, under distinct token scores and key embeddings in general position, the regularization path started in a small conic neighbourhood of it does not converge along it: either the path has finite norm or its direction differs from the fixed direction.
- Appendix E reports the counterexample to global convergence for two sequences and the experiments that measure, over random datasets and dimensions $d \in \{2, 5, 10, 100, 300, 500\}$, the share of runs that reach the globally-optimal direction, which grows with $d$: the figure separates the runs whose softmax does not saturate, the runs that converge to a locally-optimal max-margin direction and the runs that reach the globally-optimal one. Appendix F.2 of the paper notes that [[tarzanagh2023transformers]] (arXiv:2308.16898) expands this theory to one-layer transformers.

## Limits

- The results are for a tunable-token (prompt or [CLS]) attention model with a fixed key matrix, not for the self-attention weights; the paper lists the extension to self-attention as future work, which [[tarzanagh2023transformers]] then takes up.
- Global convergence of gradient descent is proved only for one sequence under equal non-optimal scores, and the appendix shows it fails for two sequences; the behavior under overparameterization is empirical.
