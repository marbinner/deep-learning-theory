---
type: paper
title: "The Effect of Attention Head Count on Transformer Approximation"
authors: [Penghao Yu, Haotian Jiang, Zeyu Bao, Ruoxi Yu, Qianxiao Li]
year: 2025
venue: "ICLR 2026"
arxiv: "2510.06662"
summary: 'For single-layer transformers approximating generalized D-retrieval tasks, D heads give efficient approximation, fewer than D heads force a parameter count exponential in the sequence length, and one large head can memorize the sequence.'
review: draft
---

## What it shows

> [!notation]
> - $h$ — the number of heads of the layer, as [[Multi-head attention]] declares it; the source writes it `h`, as this wiki does.
> - $T$ — the length of the input sequence; the source writes it `T`, which this wiki gives to the number of loops of a looped transformer.
> - $D$ — the intrinsic dimension of the target, the number of retrieval minima it asks for; the source writes it `D`.
> - $s$ — the number of heads when it is smaller than $D$; the source writes it `s`.
> - $E$ — the embedding dimension per head; the source writes it `n`, which this wiki gives to the number of training examples.
> - $M$ — the parameter count of the model; the source writes it `M`.

The number of heads is the wiki's $h$, the token content dimension is the wiki's $d$, and the number of layers of Conjecture 1 is the wiki's $L$.

- Setting: a single-layer transformer without layer normalization reading a sequence of $T$ tokens to one output vector, with $h$ heads of per-head embedding dimension $E$ and a parameter count $M$, and a target from the generalized $D$-retrieval class of Theorem 1, which the source proves dense in the continuous sequence-to-vector functions.
- Theorem 2 (1): with $h=D$ heads and per-head dimension $E=2$, the hypothesis class approximates every target of the class to any tolerance once $M$ exceeds a constant over the tolerance to a power; the error decays polynomially in $M$, independent of $T$ — one head per component feature.
- Theorem 2 (2): with $h=s<D$ heads, the minimum parameter count that reaches a given tolerance grows at least exponentially in $T$ for fixed $s$ (the source's exponent is a fixed affine function of $T$ over a linear function of $E$ and $s$, minus one): too few heads force the feed-forward block to disentangle representations whose relevant elements grow with $T$. The proof is a pigeonhole argument on subsequences that attention maps together but the target separates.
- Theorem 2 (3): with one head and per-head dimension $E\geq Td$, the whole sequence can be encoded in the classification token and a five-layer ReLU feed-forward block then approximates the target — complete memorization, at the cost of an embedding dimension growing linearly in $T$.
- Conjecture 1 (multilayer case): a necessary condition for efficient approximation of the $D$-retrieval targets by an $L$-layer transformer is $L\cdot h\geq D$, with a conjectured parameter lower bound exponential in a power of the sequence length over $Eh$; a two-layer synthetic experiment verifies the transition at $D=L\cdot h$.
- The paper reads the three cases as: enough heads allow specialization, too few force inefficient compression, and a single large head can rely on memorization (Section 5).

## Limits

- The target class is the dense family the authors construct (retrieval minima with unique global minima, their Assumption 2); the lower bound of Theorem 2 (2) is for that class, not for every continuous target, and its constant is explicit only in the regime where the token dimension and $D$ are small against $T$, which is small against the inverse tolerance.
- The model omits layer normalization and residual connections outside the feed-forward network; the authors conjecture the key lower bound survives layer normalization but do not prove it.
- Conjecture 1 is a conjecture: the $L\cdot h\geq D$ necessary condition is proved only in the one-layer case (Theorem 2 (1)–(2)) and observed in one two-layer synthetic experiment; the constants of the conjectured bound are not determined.
- Nothing is said about training: the bounds are on approximation by the hypothesis class, and the experiments verify the predicted error decay, not learnability.
