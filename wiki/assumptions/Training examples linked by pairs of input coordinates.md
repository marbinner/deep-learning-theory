---
type: assumption
summary: "Two columns per example connect its residual to the next one with opposite signs, giving orthogonal training rows."
axis: [data, target]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Deep linear network]]", "[[Diagonal linear network]]"]
review: draft
---

Let $n\ge2$, $d=2n$ and $0<\psi\le1$. Index the coordinates by pairs $(i,+),(i,-)$ for $1\le i\le n$. With $e_i$ the $i$-th coordinate vector in $\mathbb{R}^n$ and $e_{n+1}=0$, set the corresponding columns of the training matrix to

$$X_{i,+}=e_i+\psi e_{i+1},\qquad X_{i,-}=e_i-\psi e_{i+1}.$$

Give the rows strictly positive labels $y_i$. The probe $x'$ is the unit vector in $\mathbb{R}^{2n}$ selecting coordinate $(n,+)$.

> [!notation]
> - $\psi$, $e_i$ — size of the connection to the next row and the standard coordinate vector in sample space.

## Remarks

The rows are orthogonal, since the two cross terms between adjacent rows cancel. Their squared norms are $2$ for row one and $2+2\psi^2$ for every later row. Setting each coefficient in pair $i$ equal to $y_i/2$ interpolates.
