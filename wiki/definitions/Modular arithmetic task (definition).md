---
type: definition
kind: object
aliases: [Modular arithmetic tasks (definition), Modular task (definition)]
summary: A classification task whose examples are the pairs of residues modulo a modulus with the result of a binary operation as the target, a fraction of the pairs held out.
axis: [data, target]
source: "[[gromov2023grokking]]"
locator: "Section 2"
models: ["[[Modular arithmetic tasks]]"]
review: draft
---

Fix an integer $P \ge 2$, which need not be prime, and a binary operation $\circ$ on the residues $\{0, 1, \dots, P-1\}$ modulo $P$. A **modular arithmetic task** is the classification task whose examples are the $P^2$ ordered pairs of residues, with the target of a pair being the residue of the operation applied to it. Each residue is encoded as a one-hot vector, so an input pair is a vector of dimension $2P$ and the output is one of $P$ classes. A fraction $\alpha$ of the $P^2$ pairs is the training set and the rest is the test set. The accuracy of a model is the fraction of pairs on which the class of largest output is the target.

> [!notation]
> - $P$ — the modulus: the number of residues the task is defined on.
> - $\alpha$ — the training fraction: the share of the $P^2$ pairs in the training set.

```quote
Given this architecture, we then set up modular arithmetic tasks as classification problems. To this end, we fix an integer $p$ (that does not have to be prime) and consider functions over $\mathbb{Z}_{p}$. Each input integer is encoded as a one-hot vector. The output integer is also encoded as a one-hot vector. For the task of learning bivariate functions over $\mathbb{Z}_{p}$ the input dimension is $2p$, the output dimension is $p$, the total number of points in the dataset is $p^{2}$, while the model (1)–(2) has $3Np$ parameters. Finally, we split the dataset $\mathcal{D}$ into train $\mathcal{D}_{\rm train}$ and test $\mathcal{D}_{\rm test}$ subsets, and furnish this setup with the MSE loss function.
```

## Remarks

- The source writes the modulus as `p`; this wiki writes $P$, because $p$ is the number of parameters everywhere. The source writes the training fraction as `\alpha`, which is kept.
- The operation fixes the target. The case $\circ$ is addition is the [[Modular addition task]], which is also studied with the two operands presented as separate tokens rather than one-hot vectors, as in [[nanda2023progress]] and [[power2022grokking]]. The case of multiplication is studied by [[power2022grokking]] and by [[gromov2023grokking]], the latter without an analytic solution.
- The definition fixes the data and the target only. The architecture, the loss, the optimizer and the size of the network are conditions that a result names separately.
