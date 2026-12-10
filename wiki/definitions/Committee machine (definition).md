---
type: definition
kind: object
aliases: [Committee machine model, Hard committee machine]
summary: A two-layer network whose second layer is fixed to unity, so that the output is the sign of the sum of the signs of K linear functions of the input, studied in the teacher-student setting.
axis: architecture
source: "[[aubin2019committee]]"
locator: "Section 2, Eq. (1)"
models: ["[[Committee machine]]"]
review: draft
---

A **committee machine** is a two-layer network with $K$ hidden units, each unit the [[Threshold network (definition)|threshold]] of one linear function of the input, and an output layer fixed to unity, so that the output of the network on the input $x$ is

$$y = \mathrm{sign}\Big( \sum_{l=1}^{K} \mathrm{sign}\big(w_l^\top x\big) \Big),$$

where $w_l \in \mathbb{R}^d$ is the weight vector of hidden unit $l$. The output is the sign of the sum of the $K$ hidden votes: it is positive when more hidden units vote positively than negatively. Because the second layer never changes, the only structure to learn is the $K$ hidden weight vectors.

> [!notation]
> - $\mathrm{sign}$ — the sign function: $+1$ for a positive argument, $-1$ for a negative one.

```quote
This is possibly the simplest version of a two-layers neural network where all the weights in the second layer are fixed to unity, and we illustrate it in Fig. 1. Denoting $Y_{\mu}$ the label associated with a $n$-dimensional sample $X_{\mu}$, and $W_{il}^{*}$ the weight connecting the $i$-th coordinate of the input to the $l$-th node of the hidden layer, it is defined by:

$$Y_{\mu}={\rm{\text{ sign}}}\Big[\sum_{l=1}^{K}{\text{ sign}}\Big(\sum_{i=1}^{n}X_{\mu i}W_{il}^{*}\Big)\Big]\,.$$

We concentrate here on the teacher-student scenario: [...] The student is then given the $m$ input-output pairs $(X_{\mu},Y_{\mu})_{\mu=1}^{m}$ and knows the distribution $P_{0}$ used to generate $W_{il}^{*}$. The goal of the student is to learn the weights $W_{il}^{*}$ from the available examples $(X_{\mu},Y_{\mu})_{\mu=1}^{m}$ in order to reach the smallest possible generalization error
```

## Remarks

- The definition is the one of [[aubin2019committee]], Section 2, which fixes the output layer to unity and the activation of both layers to the sign function; the source writes the input dimension as `n`, the number of hidden units as `K`, the samples as `X_μ` and the labels as `Y_μ`, and this note writes $x$, $w_l$, $y$ for a single example.
- [[monasson1996learning]] study a variant they call the tree-like committee machine, in which the $K$ hidden units read $K$ disjoint blocks of the input rather than the whole input; their definition is the same sign of a sum of threshold units with the output layer fixed.
- The sign of a sum is a majority vote of the hidden units. The parity machine, which multiplies the hidden votes instead of summing them, is another model of the source's general framework ([[aubin2019committee]], Section 3.1).
- The activation of a [[Threshold network (definition)|threshold network]] is the indicator of its argument being non-negative; the committee machine's units output the sign, $-1$ or $+1$, and their sum is taken before the output sign.
