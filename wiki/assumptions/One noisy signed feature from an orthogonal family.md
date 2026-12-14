---
type: assumption
summary: One feature and its sign are hidden. Each label independently flips the signed feature value with the same probability.
axis: [data, target]
models: ["[[Sparse parity]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Sparse parity]]"]
review: draft
---

Fix an input law and $M\ge2$ known functions $\psi_j$ taking values in $\{-1,1\}$. Assume $\mathbb E[\psi_j(x)\psi_k(x)]=0$ for $j\ne k$. Choose $J$ uniformly among their indices and $s$ uniformly in $\{-1,1\}$, independently. Draw these two hidden quantities **once** for the entire task. For each training or test pair independently given this choice, draw a fresh input and set

$$y=s\psi_J(x)Z,\qquad Z\in\{-1,1\},\qquad
\mathbb E Z=\beta,\qquad 0<\beta<1.$$

The sign $Z$ is independent of the input and freshly drawn for each example. Its flip probability is $(1-\beta)/2$. Thus the regression function for the task is $f^\star(x)=\beta s\psi_J(x)$. The learner sees the $n$ training pairs and the candidate family. Any other randomness available to it is independent of the task and the draws. Success probabilities average over the hidden choice, training examples and learner randomness.

> [!notation]
> - $M$, $\psi_j$ — number of unsigned candidates and candidate of index $j$.
> - $J$, $s$ — hidden index and sign.
> - $Z$, $\beta$ — noise sign and its mean.

## Remarks

The orthogonality condition concerns two functions evaluated on the same input. It allows dependence among three or more feature values. The [[On the Boolean cube the third moment finds a hidden linear or cubic feature|Boolean example]] uses products of signs rather than independent feature columns.
