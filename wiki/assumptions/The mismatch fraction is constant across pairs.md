---
type: assumption
summary: The permutation is chosen uniformly among those moving a fixed number of indices, so the mismatch indicator of each pair equals one with the same probability and the mismatch fraction is a single constant across the pairs.
axis: data
source: "[[slawski2019pseudo]]"
locator: "Assumption (A1), Section 2"
review: draft
---

The permutation $\pi^\star$ is chosen uniformly at random from the permutations that move exactly $\mu$ indices, so that the mismatch indicator $z_i = \mathbf{1}(\pi^\star(i) \neq i)$ of each pair satisfies $\mathbb{P}(z_i) = \alpha_\star = \mu/n$ by symmetry. Assumption (A1) states this uniform choice; it does not itself assert that $z_i$ is independent of the data. The source's Remark (i) notes that (A1) can be relaxed to the indicators $\{z_i\}$ being independent of the data $(x_i, y_i)$ with $\mathbb{P}(z_i) = \alpha_\star$, which does not even require $\pi^\star$ to be a permutation (Section 2, Remark i).

> [!notation]
> - $\pi^\star$ — the unknown permutation that gives the observed order of the responses.
> - $z_i$ — the mismatch indicator of pair $i$: one if the response of the pair comes from a different unit than its predictor, zero otherwise.
> - $\alpha_\star$ — the fraction of mismatched pairs: $\mathbb{P}(z_i) = \alpha_\star$ for every $i$.
> - $\mu$ — the number of mismatched pairs. The source writes it `k`.

```quote
The permutation $\pi^{*}$ is assumed to be chosen uniformly at random from the set of permutations [...] moving exactly $k$ indices of $\{1,\ldots,n\}$.
```

## Remarks

- The source notes that (A1) can be relaxed: it suffices that the indicators $\{z_i\}$ are independent of the data and satisfy $\mathbb{P}(z_i) = \alpha_\star$, which does not even require $\pi^\star$ to be a permutation (Section 2, Remark i).
- The mismatched response is then drawn from the marginal distribution of $y$: a mismatched pair shares the distribution of the response but not the unit, and the model has no structure tying the two records of a mismatched pair together beyond the shared distribution.
- This is the assumption that makes the pseudo-likelihood of [[The shuffled-regression pseudo-likelihood is asymptotically normal and estimates the mismatch fraction]] a composite likelihood over independent terms.