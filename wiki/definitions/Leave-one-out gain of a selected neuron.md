---
type: definition
kind: quantity
assumes: ["[[Training set drawn independently from the data distribution]]", "[[Real-valued labels]]", "[[Squared loss]]"]
summary: Recompute the neuron selection after removing each example and measure the selected contribution only on the omitted point.
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Fix an algorithm and its random draws independently of an [[Training set drawn independently from the data distribution|independent sample]] $S$. Given any training list $U$, the algorithm supplies two functions, a background $g_U$ and a selected signed feature $\chi_U$. For example, take the first predicted crossing and use a zero background. Supply zero functions for a missing event. With $z=(x,y)$ define the pointwise [[Change in population loss from a neuron at fixed weights|gain]] and its mean on a fresh example by

$$F_U(z)=\chi_U(x)\big(y-g_U(x)-\chi_U(x)/2\big),\qquad
\mu_U=\mathbb E_z F_U(z).$$

The **leave-one-out gain** and the training gain are respectively

$$Q=\frac1n\sum_i F_{S_{-i}}(z_i),\qquad
P=\frac1n\sum_i F_S(z_i).$$

The list $S_{-i}$ omits example $i$. Recompute the entire selection, normalization and background on that list using the same starting randomness. Freezing the identity chosen on all of $S$ can leak the omitted label. The target for an individual forecast is $\mu_S$.

> [!notation]
> - $z$, $U$ — one labeled example and a fitting list.
> - $F_U$, $\mu_U$ — gain function selected using the list and its population mean.
> - $Q$, $P$ — leave-one-out gain and training gain for the full sample.

## Derivation

The difference in half squared losses with and without the contribution gives the displayed pointwise score. Independence gives $\mathbb E[F_{S_{-i}}(z_i)\mid S_{-i}]=\mu_{S_{-i}}$. This scores a rule trained on $n-1$ examples. The [[How stability controls the error of a leave-one-out neuron gain|stability calculation]] separates this difference in training size from variation in the omitted scores.
