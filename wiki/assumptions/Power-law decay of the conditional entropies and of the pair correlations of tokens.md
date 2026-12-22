---
type: assumption
summary: "In the text, the entropy of the next token given the previous k tokens approaches its limit as a power of k, and the covariance between two tokens at a distance k falls as another power of k."
axis: [data, target]
source: "[[cagnetta2026deriving]]"
locator: "Section 3, Eqs. (6) and (7); Appendix A"
uses: ["[[Conditional entropy]]"]
review: draft
---

The data are sequences of tokens from a stationary distribution over a finite vocabulary. Two exponents describe them.

- **Entropy decay.** Let $\mathrm{H}_k$ be the [[conditional entropy]] of the next token given the $k$ tokens before it, and $\mathrm{H}_\infty$ its limit. Then $\mathrm{H}_k - \mathrm{H}_\infty \asymp k^{-\gamma}$.
- **Correlation decay.** Let $\Gamma_k$ be the matrix of covariances between the indicators of the token at one position and of the token $k$ positions later. Its largest singular value falls as $\lVert \Gamma_k \rVert_{\mathrm{op}} \asymp k^{-\beta}$.

```quote
To turn Eq. 5 into a prediction of the data-limited scaling law, we resort to two empirically-motivated hypotheses about the decay of the next token conditional entropy $H_{n}$ with the length $n$ of the conditioning context, and the decay of token-token correlation strength $\|C(n)\|_{\mathrm{op}}$ with the time separation $n$.
```

> [!notation]
> - $\mathrm{H}_k$ — the conditional entropy of the next token given the $k$ tokens before it.
> - $\Gamma_k$ — the covariance matrix between the indicators of two tokens at a distance $k$.
> - $\gamma$ — the exponent with which the conditional entropy approaches its limit.
> - $\beta$ — the exponent with which the correlation between two tokens falls with their distance.
> - $\lVert \cdot \rVert_{\mathrm{op}}$ — the largest singular value of a matrix.

## Remarks

- On WikiText the measured correlations follow two power laws in turn, with a local peak near a distance of ten tokens. The source uses the exponent of distances up to about 32 (Section 4.1.2).
- The first part is a form of Hilberg's hypothesis on the entropy of text.
