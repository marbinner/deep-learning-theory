---
type: assumption
summary: "Each row of the transition matrix is drawn from the uniform Dirichlet distribution, so every transition row is equally likely."
axis: data
source: "[[edelman2024evolution]]"
locator: "Section 2.1 and Appendix A"
review: draft
---

For [[Markov chain sequence data (definition)|Markov chain sequence data]], each row of the transition matrix $P$ is drawn from the Dirichlet distribution with concentration parameters $\alpha_1=\dots=\alpha_k=1$. This is the uniform distribution over the probability simplex of dimension $k-1$: every transition row is equally likely. The source states this prior in Section 2.1 and Appendix A, and says that it uses it unless another distribution is stated.

```quote
Each row of the matrix is sampled from a Dirichlet distribution with concentration parameter $\bm{\alpha}$, i.e. $\mathcal{P}_{i,:}\sim\mathrm{Dir}(\bm{\alpha})$. Unless stated otherwise, we set $\bm{\alpha}=(1,\ldots,1)^{\top}$, corresponding drawing the row from a uniform distribution over the simplex.
```

## Remarks

- The source also draws the initial state from the stationary distribution of the chain, which the definition of Markov chain sequence data records; this note is only about the prior over transition rows.
- The uniform prior is what makes the posterior mean in [[In-context bigram prediction (definition)|in-context bigram prediction]] the smoothed in-context transition frequency, with one pseudo-count per state.