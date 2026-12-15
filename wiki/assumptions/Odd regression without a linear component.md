---
type: assumption
summary: "The input law is symmetric and the odd conditional mean is orthogonal to all linear functions of the input."
axis: [data, target]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Sparse parity]]","[[Predicting the learned function from early training]]"]
review: draft
---

Take a finitely supported law on input and label pairs, with $x$ distributed as $-x$. The conditional mean $f^\star(x)=\mathbb E[y\mid x]$ is odd and has positive squared norm. Require $\mathbb E[yx]=0$. By conditioning on the input, this says that $f^\star$ is orthogonal to every linear form in $x$.
