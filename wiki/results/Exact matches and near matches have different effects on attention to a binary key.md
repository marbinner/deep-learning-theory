---
type: result
summary: "When binary distractors produce order-one exact matches, their number stays random. The total relative weight of all imperfect matches can converge to a positive constant even when no exact match occurs."
rigor: proved
kind: proposition
assumes: ["[[Independent binary distractors with an exact target key]]", "[[Attention map]]"]
uses: ["[[Scaled dot-product attention]]"]
architectures: ["[[Transformers]]"]
independent-of: [target, initialization, objective, algorithm]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Attention mechanism]]", "[[Interference between similar keys]]"]
review: draft
---

Can similar keys take most of the attention even if the requested key is unique?

Take one row of [[Scaled dot-product attention|scaled dot-product attention]] with [[Independent binary distractors with an exact target key|binary keys]]. Write $Y$ for the attention weight of the designated target position. Set $a=q/(1-q)$ and suppose $d_{\text{key}}a\exp(-\beta)\to s$ with $0\leq s<\infty$. Then $Y$ converges in distribution to

$$\frac{1}{1+P+\alpha(\exp(s)-1)}.$$

The integer $P$ counts exact copies in the limit and has a Poisson distribution of mean $\alpha$. The other distractors contribute a deterministic term. **Conditional on no exact copy**, the weight converges in probability to $1/(1+\alpha(\exp(s)-1))$. If $d_{\text{key}}a\exp(-\beta)\to\infty$, then $Y$ tends to zero in probability even under this conditioning.

For instance, with $M=2^{d_{\text{key}}}$ uniform distractors and $\beta=\log d_{\text{key}}$, the limiting weight when the target is unique is $1/\mathrm{e}$. The target still has the largest individual score.

> [!notation]
> - $Y$ — target position's share of the attention.
> - $a$ — odds of a mismatch in one coordinate.
> - $s$ — limit of the dimension times the mismatch odds times the relative weight for one mismatch.
> - $P$ — limiting count of exact copies among distractors.

```figure
id: similar-key-weight
title: Attention lost to near matches alone
about: Each curve fixes the number of exact copies. Moving right increases the contribution from imperfect matches. With one expected copy and no actual copies, the weight falls from one to about 0.37 at a mismatch scale of one.
x: mismatch scale s | 0 .. 3
y: limiting target weight | 0 .. 1.02
control: copies | expected exact copies | 0.25, 0.5, 1, 2, 4 | 1
let: near = copies*(exp(x)-1)
series: no copies | 1/(1+near)
series: one copy | 1/(2+near)
series: two copies | 1/(3+near)
```

## Proof

Each mismatch reduces the dot product with the unscaled target by two. The query multiplier and attention normalization therefore reduce the score by $\beta$ per mismatch. Divide all softmax terms by the target term. A distractor with $h$ mismatches contributes $z^h$ where $z=\exp(-\beta)$.

Write $D=d_{\text{key}}$, $u=(1-q)^D$ and let $J$ count the exact copies. Then $J$ is binomial with parameters $M,u$. For each fixed integer $k\geq0$,

$$\mathbb{P}(J=k)=\binom{M}{k}u^k(1-u)^{M-k}\to \mathrm{e}^{-\alpha}\frac{\alpha^k}{k!}$$

since $u\to0$ and $Mu\to\alpha$. These limiting probabilities sum to one.

Let $Z$ sum the relative weights of distractors with at least one mismatch. The binomial expansion and independence across distractors give

$$\mathbb{E}Z=Mu\left[(1+az)^D-1\right],\qquad
\operatorname{Var}(Z)\leq Mu\left[(1+az^2)^D-1\right].$$

The second bound sums the individual second moments. For finite $s$, $Daz\to s$ and $Daz^2\to0$, so the mean tends to $\alpha(\exp(s)-1)$ and the variance tends to zero. Thus $Z$ converges in probability to that constant. Substitution into $Y=1/(1+J+Z)$ proves the limit without requiring independence of $J$ and $Z$.

For divergent $Daz$, the mean of $Z$ is at least $MuDaz$ and diverges. Each summand is bounded by one, so the variance is at most the mean. Chebyshev's inequality gives $Z/\mathbb{E}Z\to1$ in probability. In both cases the probability of any deviation event conditional on $J=k$ is bounded by its unconditional probability divided by $\mathbb{P}(J=k)$, whose limit is positive. This proves the conditional claims.

> [!notation]
> - $h$ — number of mismatches of a distractor.
> - $z$ — relative weight for a single mismatch.
> - $D$ — shorthand for the key dimension.
> - $u$ — probability of an exact copy.
> - $J$ — number of exact copies at finite dimension.
> - $Z$ — sum of relative weights over all imperfect matches.

## Remarks

With scalar value one at the target and zero elsewhere, $1-Y$ is the absolute error in retrieving that value. Other value assignments can cancel or reinforce the effect. The calculation models a single head with independent sign flips and leaves open what happens for keys learned from correlated tokens.
