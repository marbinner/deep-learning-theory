---
type: result
summary: "Sequential rank-one edits of an MLP's linear associative memory leave each untouched association with an interference term: the sum over edits of the normalized whitening-space inner product of the edit key times the edit residual."
rigor: proved
provenance: published
source: "[[hu2025knowledge]]"
locator: 'Expanding to Lifelong Editing and How to Understand $p(\cdot,\cdot)$, Eqns. (3)–(11) and (16)–(17)'
assumes: ["[[Rank-one model editing]]"]
uses: ["[[Rank-one model editing]]"]
about: ["[[Editing a fact and its consequences]]"]
independent-of: [data, target, objective, initialization, regime]
architectures: ["[[Transformers]]"]
review: draft
---

An MLP read as a [[Transformer feed-forward layer as a key-value memory|key-value memory]] stores keys in the columns of a matrix $U$ with uncentered covariance $C = UU^\top$. Apply [[rank-one model editing]] $n$ times in sequence, with edit keys $\kappa_1, \dots, \kappa_n$ and edit values $\nu_1, \dots, \nu_n$, and let $\delta_i = \nu_i - W_{i-1}\kappa_i$ be the residual of the $i$-th edit on the weights as they stand before it. The source shows that the updated matrix pairs each stored key $\kappa_j$ with a value that differs from its value before the edits by

$$\Delta_o[:,j] = \sum_{i=1}^{n} q(\kappa_i, \kappa_j)\, \delta_i, \qquad q(\kappa_i, \kappa_j) = \frac{(C^{-1}\kappa_i)^\top \kappa_j}{(C^{-1}\kappa_i)^\top \kappa_i},$$

and the same coefficient appears in the interference of one edited association with the edits that follow it. The coefficient $q(\kappa_i, \kappa_j)$ is the dot product of $\kappa_i$ and $\kappa_j$ in the whitening space of $C$, normalized; it vanishes exactly when the two keys are orthogonal in that space. Lossless editing of every association therefore requires every interference coefficient to vanish, which the source reads as requiring the knowledge activations to be orthogonal in the whitening space; with non-zero coefficients the source's derivation leaves an interference term in the sum that need not vanish. The derivation is proved in the source for the closed-form update; what it does not give is a bound on how much interference a given key geometry produces after a given number of edits, though its Appendix H illustrates the accumulation empirically.

```quote
Next, let $\delta(v_{e_{i}})=v_{e_{i}}-W_{i-1}k_{e_{i}}\in\mathbb{R}^{d}$ represent the difference vector between the optimized value and the current value when editing the $i$-th piece of knowledge, and define the coefficient $p(k_{e_{i}},k_{j})=\frac{(C^{-1}k_{e_{i}})^{T}k_{j}}{(C^{-1}k_{e_{i}})^{T}k_{e_{i}}}\in\mathbb{R}$. Then, we obtain

$$\Delta_{o}[:,j]=\sum_{i=1}^{n}p(k_{e_{i}},k_{j})\delta(v_{e_{i}}).$$

(11)

Ideally, we want $\Delta_{o}[:,j]=\boldsymbol{0}$ to achieve lossless knowledge editing, ensuring that the original knowledge of the model remains unaffected. However, since $\delta(v_{e_{i}})=v_{e_{i}}-W_{i-1}k_{e_{i}}\neq\boldsymbol{0}$ (as this is the premise; if $\delta(v_{e_{i}})=\boldsymbol{0}$, then there is no need for editing), we can only hope that $p(k_{e_{i}},k_{j})=0$. This would eliminate the interference on the $j$-th original knowledge.
```

> [!notation]
> - $U$ — the matrix whose columns are the keys already stored in the linear associative memory, as in [[Rank-one model editing]].
> - $C$ — the uncentered covariance $UU^\top$ of the stored keys, as in [[Rank-one model editing]].
> - $\kappa_i$ — the key of the $i$-th edit, written `\kappa_e` with a subscript in the source.
> - $\delta_i$ — the residual $\nu_i - W_{i-1}\kappa_i$ of the $i$-th edit on the weights before it; the source writes it `\delta(v_e)` with an argument.
> - $\Delta_o$ — the matrix whose column $j$ is the change in the value the updated memory pairs with the stored key $\kappa_j$; the source writes it `\Delta_o`.
> - $q(\cdot,\cdot)$ — the interference coefficient of two keys: the normalized dot product of the two keys in the whitening space of $C$, as in Eqn. (16) of the source; the source writes it `p`.

```figure
id: edit-interference-whitened-keys
title: Edits interfere only when the keys are not orthogonal
about: A schematic of the setting of [[Overlapping keys make sequential edits interfere in proportion to their normalized inner product]], drawn from [[hu2025knowledge]], "Expanding to Lifelong Editing" and "How to Understand $p(\cdot,\cdot)$": in the whitening space of the key covariance, an edit key that is not orthogonal to an untouched key gives the edit's interference term a non-zero coefficient, while orthogonal keys leave the untouched value unchanged. The lengths and angles are invented to show the picture, not measured.
frame: -0.8 .. 14.4 | -0.8 .. 6.6
text: (3.0, 6.1) | overlapping keys
text: (11.0, 6.1) | orthogonal keys
line: (0.6, 0.6) (5.6, 0.6) | | grey
line: (0.6, 0.6) (0.6, 5.2) | | grey
arrow: (0.6, 0.6) (4.2, 0.6) | untouched key | above
arrow: (0.6, 0.6) (2.9, 2.9) | edit key | left
line: (8.6, 0.6) (13.6, 0.6) | | grey
line: (8.6, 0.6) (8.6, 5.2) | | grey
arrow: (8.6, 0.6) (12.2, 0.6) | untouched key | above
arrow: (8.6, 0.6) (8.6, 3.6) | edit key | left
text: (3.0, 0.05) | the edit interferes | second
text: (11.0, 0.05) | the edit does not | second
```

## Proof

Proved in [[hu2025knowledge]], "Expanding to Lifelong Editing": the closed-form update of [[rank-one model editing]] is applied recursively, each edit adding $\Lambda_i (C^{-1}\kappa_i)^\top$ to the weights; the values paired with the stored keys after $n$ edits are then the original values plus a sum of terms, each the residual of one edit times the coefficient $q$, which the paper rewrites in Eqns. (16)–(17) as a normalized inner product in the whitening space. The source rewrites the coefficient in the whitening space in Eqns. (16)–(17) and proves in its Appendix B that $C^{-1/2}$ is the whitening transformation.

## Remarks

- On [[Editing a fact and its consequences]]: this result derives the exact interference term the sequential rank-one edits leave on each untouched association and proves that the source's lossless editing — only the target knowledge updated, unrelated knowledge unaffected, the problem's preservation property — requires every interference coefficient $q(\kappa_i, \kappa_j)$ to vanish, that is, all keys mutually orthogonal in the whitening space; it states a necessary condition on the keys of a layer's associations for the closed-form update to leave unrelated associations unchanged, in the linear associative memory of the MLP layer.
- The result is about the linear associative memory that the update formula acts on; it says nothing about the nonlinearity of the surrounding network or about whether training keeps the keys in any particular geometry.
- The coefficient $q$ is not bounded by 1: the whitening normalization divides by $\kappa_i^\top C^{-1} \kappa_i$, and the source reports values above $0.95$ for pairs of closely related subjects in the first layer of the four models it studies, and $1.00$ in GPT-J ([[hu2025knowledge]], "Universal in Language Models").
- The source's Appendix H illustrates the accumulation of the interference on GPT-J edited with [[rank-one model editing]]: the confidence of untouched knowledge falls as edits continue, until the model forgets it. The statement here does not quantify when that happens.
- The source writes the keys as `k` with subscripts, the interference coefficient as `p` and the interference matrix as `\Delta_{o}`; this note writes the edit keys $\kappa_i$ and the coefficient $q$, because $p$ is the wiki's symbol for the number of trainable parameters and $K$ its kernel symbol.