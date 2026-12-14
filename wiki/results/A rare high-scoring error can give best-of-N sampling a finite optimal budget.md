---
type: result
summary: "If correctness by score first increases and then decreases, best-of-N accuracy can switch from increasing to decreasing at most once. A one percent chance of a top-scoring wrong answer gives an example with an optimum of 23 draws."
rigor: proved
kind: proposition
assumes: ["[[Correctness by ordered verifier score]]", "[[Repeated sampling from a language model]]", "[[Pass-fail problems]]", "[[Best-of-N sampling]]"]
architectures: ["[[Transformers]]"]
independent-of: [data, initialization, objective, regime]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Test-time compute scaling]]", "[[Selection with a fallible verifier]]"]
review: draft
---

Consider [[Best-of-N sampling|best-of-$N$ sampling]] on one fixed problem. Each independent draw from a transformer has the same joint law of correctness and score. Use [[Correctness by ordered verifier score|ordered score levels and uniform tie breaking]]. Write $A_N$ for the probability that the selected candidate is correct. Then

$$A_{N+1}-A_N=\sum_{j=1}^{J-1}(q_{j+1}-q_j)(1-F_j)F_j^N.$$

Suppose correctness is nondecreasing up to some score level and nonincreasing thereafter, with at least one strict decrease. Accuracy eventually decreases strictly. Its increments can change sign only once, from positive to negative, with at most one zero. The first $N\geq1$ with a nonpositive increment maximizes accuracy. If the increment is zero there, the next budget ties it.

**Example.** A wrong answer gets the lowest score with joint probability $0.89$, a correct answer gets the middle score with probability $0.10$, and a wrong answer gets the highest score with probability $0.01$. These are the only outcomes. Accuracy peaks at **23 draws** even though the probability of finding at least one correct candidate keeps increasing.

> [!notation]
> - $A_N$ — probability of selecting a correct answer from $N$ candidates.

```figure
id: verifier-rare-errors
title: When the best score belongs to a wrong answer
about: A draw is correct with probability 0.1. A top-scoring error beats every correct answer. The accuracy of the selected candidate peaks at 23 draws for the default error probability of 0.01. Coverage counts any correct answer in the set. Read the curves at integer budgets.
x: candidates | 1 .. 120
y: success probability | 0 .. 1.02
control: rare | top-scoring error probability | 0, 0.001, 0.005, 0.01, 0.02, 0.05 | 0.01
series: any correct | 1-0.9^x
series: selected answer correct | (1-rare)^x-(0.9-rare)^x
```

## Proof

The probability that the maximum score is exactly at level $j$ is $F_j^N-F_{j-1}^N$. Conditional on the vector of scores, every candidate at the maximum has the same conditional probability $q_j$ of being correct, by independence across draws. Thus

$$A_N=\sum_{j=1}^J q_j(F_j^N-F_{j-1}^N)
=q_J-\sum_{j=1}^{J-1}(q_{j+1}-q_j)F_j^N.$$

Subtracting consecutive values gives the increment formula. It also shows that if correctness is nondecreasing throughout, accuracy never decreases.

Otherwise, under the stated shape restriction let $k$ be the first index with $q_{k+1}<q_k$. Divide the increment by $F_k^N>0$. All positive terms have indices below $k$ and decay strictly to zero since $F_j/F_k<1$ there. The term at $k$ is a fixed negative number, and any later nonzero terms are negative and grow in magnitude. The scaled increment therefore becomes negative and stays negative. It decreases strictly unless the only nonzero term is the negative constant. This gives the sign and tie claims.

In the example a correct answer wins exactly when no top error appears and the draws are not all low errors. Hence

$$A_N=0.99^N-0.89^N,\qquad A_{N+1}-A_N=0.11(0.89)^N-0.01(0.99)^N.$$

The increment is positive precisely for $N<\log(11)/\log(99/89)$, between 22 and 23. The chance that any candidate is correct is $1-0.9^N$.

## Remarks

A rare high score matters through both its frequency and the conditional correctness of the answers that earn it. The example specifies these probabilities exactly. Estimating them from a small pilot, and predicting whether the same peak survives averaging across problems, are separate questions.
