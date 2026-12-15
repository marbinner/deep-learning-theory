---
type: result
summary: Adding the embedding direction of a concept to a context raises the probability of that concept, within the pair of its two tokens, and leaves the conditional probability of every causally separable concept unchanged.
rigor: proved
kind: theorem
provenance: published
source: "[[park2023linear]]"
locator: "Theorem 2.5"
assumes: ["[[Softmax language model]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: ["[[Linear representation hypothesis]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let a [[softmax language model]] have embedding vectors $e(x)$, and let $\bar e_c$ be the [[embedding concept direction]] of a [[concept variable]] $c$. Fix a context $x$ and a concept $c'$ that is causally separable from $c$, and consider the intervened context vector $e(x) + \beta\bar e_c$ for a scale $\beta \in \mathbb{R}$.

Then, within the pair of tokens that differ only in the off-target concept $c'$, at a fixed value of the target concept $c$, the probability that the next token is the $c'=1$ member, conditioned on its being one of the pair, is constant in $\beta$. Within a pair that differs only in the target concept $c$, at a fixed value of the off-target concept $c'$, the probability that it is the $c=1$ member, conditioned on its being one of the pair, is increasing in $\beta$. The four tokens are $v_{00}$, $v_{10}$, $v_{01}$ and $v_{11}$, named by the values of $c$ and $c'$, and each pair is one of the two pairs of that quadruple with one of the two concepts held fixed.

```quote
Theorem 2.5 (Intervention Representation) . Let $\bar{\lambda}_{W}$ be the embedding representation of a concept $W$. Then, for any concept $Z$ that is causally separable with $W$, $\displaystyle\mathbb{P}(Y=Y(W,1)~|~Y\in\{Y(W,0),Y(W,1)\},\lambda+c\bar{\lambda}_{W})$ is constant in $c\in\mathbb{R}$, and $\displaystyle\mathbb{P}(Y=Y(1,Z)~|~Y\in\{Y(0,Z),Y(1,Z)\},\lambda+c\bar{\lambda}_{W})$ is increasing in $c\in\mathbb{R}$.
```

> [!notation]
> - $\beta$ — the scale of an intervention along an embedding concept direction.
> - $v_{00}$ — the next token when $c=0$ and $c'=0$; likewise $v_{10}$ when $c=1$ and $c'=0$, $v_{01}$ when $c=0$ and $c'=1$, and $v_{11}$ when both are $1$.

## Proof

In the source, by applying the measurement theorem to the intervened context vector and splitting the log-odds into a term of the original context and a term in $\beta$ (Appendix B.3). The first probability is constant because the embedding direction of $c$ is orthogonal to the unembedding direction of every causally separable concept, and the second increases because its inner product with the unembedding direction of $c$ is positive (Lemma 2.4).

## Remarks

The source writes the scale of the intervention as `c` and the concept as `W`. This note writes the scale $\beta$ and the concept $c$, because $c$ is the concept variable in this notation.

The theorem is about a context vector, not about a prompt: it says what happens when $\bar e_c$ is added to $e(x)$. In the experiments the paper builds $\bar e_c$ from the unembedding direction with the causal inner product, and reports that the intervened model's most likely next words follow the concept.

The first clause is a conditional statement about the two values of the off-target concept: within the pair that differs only in $c'$, at a fixed value of the target concept $c$, adding the direction leaves the conditional probability of the two where it was. The second clause is a conditional statement about the two values of the target concept: for a fixed value of the off-target concept, adding the direction makes the target value more likely.
