---
type: assumption
summary: "Successive training inputs overlap in one coordinate and auxiliary examples constrain the output weights of the first group of units."
axis: [data, target]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

Use the input blocks of [[A sparse two-layer network with two final units]] and the constants $\beta,\kappa$ of [[A polynomial activation with a simple zero and a double zero]]. There are $n=2s-1$ training rows. Set all entries not mentioned below to zero.

- For main example $1\le i\le s$ set $U_i=1$. Also set $U_{i-1}=-\beta$ if $i>1$, and $r=1$ if $i=s$. The first label is one and the remaining main labels are zero.
- For auxiliary example $s+i$ with $1\le i<s$, set $V_i=1$ with label $\kappa$.

Take $x'$ to have $z=1$ and all other entries zero.

## Remarks

The probe has unit norm and is fixed before choosing any weights. No training example uses $z$. In the main block of $s$ rows the matrix on $U$ is the identity minus $\beta$ times a shift by one coordinate. The auxiliary rows use disjoint coordinates.
