---
type: definition
kind: object
axis: objective
summary: The GloVe objective, a weighted least-squares fit of the logarithm of the word-context co-occurrence counts by a product of two vectors and two biases.
source: "[[Pennington et al. (2014)]]"
locator: "Section 3, Equations (7) to (9)"
uses: ["[[Word-context co-occurrence data]]"]
review: draft
---

The **GloVe objective** fits the logarithm of the co-occurrence count of a word and a context by a bilinear model with a bias for each, and weights each pair's squared error by a function of its count:

$$J = \sum_{a} \sum_{z} \omega(n_{az}) \bigl( u_a^\top v_z + \beta_a + \beta_z - \log n_{az} \bigr)^2 , \qquad \omega(n_{az}) = \begin{cases} (n_{az}/\tau)^{\alpha} & n_{az} < \tau , \\ 1 & \text{otherwise} , \end{cases}$$

where the sums run over all word-context pairs of the vocabulary, including the pairs that never occur. The model is the equation $u_a^\top v_z + \beta_a + \beta_z = \log n_{az}$, which the objective fits: the two biases absorb the terms that depend on one word alone, so that the inner product carries the association between the two.

```quote
Next, we note that Eqn. (6) would exhibit the exchange symmetry if not for the $\log(X_i)$ on the right-hand side. However, this term is independent of $k$ so it can be absorbed into a bias $b_i$ for $w_i$. Finally, adding an additional bias $\tilde{b}_k$ for $\tilde{w}_k$ restores the symmetry, [...] Eqn. (7) is a drastic simplification over Eqn. (1), but it is actually ill-defined since the logarithm diverges whenever its argument is zero. [...] We propose a new weighted least squares regression model that addresses these problems. Casting Eqn. (7) as a least squares problem and introducing a weighting function $f(X_{ij})$ into the cost function gives us the model [...] where $V$ is the size of the vocabulary.
```

> [!notation]
> - $J$ — the objective: the quantity that training minimizes.
> - $u_a$ — the vector of the word $a$, a row of the word matrix.
> - $v_z$ — the vector of the context $z$, a row of the context matrix.
> - $\beta_a$ — the bias of the word $a$; the bias of the context $z$ is $\beta_z$.
> - $\omega$ — the weighting function of the pair count.
> - $\tau$ — the cutoff count at which the weighting stops increasing.
> - $\alpha$ — the exponent of the weighting below the cutoff.

## Remarks

- The source writes the word vector as `w`, the context vector as `w̃`, the biases as `b` and `b̃`, the co-occurrence count as `X` and its size as `V`; this page writes $u_a$, $v_z$, $\beta_a$, $\beta_z$ and $n_{az}$, because $w$ is the weight vector of a unit and $b$ a bias vector in the notation of the wiki.
- The source derives the log-bilinear form from the ratio of co-occurrence probabilities and selects the function by requiring it to depend on the difference of the two vectors and to be a homomorphism from addition to multiplication (Section 3). The form is a modelling choice, not a theorem.
- The weighting function is chosen so that it vanishes at zero, does not over-weight rare pairs and does not over-weight frequent ones. The source uses $\alpha = 3/4$, reports that it gives a modest improvement over $\alpha = 1$, and says that the performance depends weakly on the cutoff $\tau$, which it fixes at $100$ (Section 3).
- The objective is trained by stochastic gradient descent, with AdaGrad, on the nonzero entries of the co-occurrence matrix only (Section 4.2). The unobserved pairs enter the sum with weight zero.
- Unlike the objective of [[Skip-gram with negative sampling objective]], which factorizes a matrix built from the counts, this one fits the logarithm of the counts directly, and the bias terms are part of the model rather than an offset added afterwards.
