---
type: result
summary: In the equal-weight two-Gaussian GMM-GAN, optimal discriminator updates converge from bounded separated initial means to the data distribution in TV without mode collapse.
rigor: proved
kind: theorem
provenance: published
source: "[[li2018limitations]]"
locator: "Theorem 4.1 and Lemma 4.5"
assumes: ["[[Generative adversarial network (definition)]]", "[[Generative adversarial game (definition)]]", "[[Two equal-weight unit-variance Gaussian modes]]", "[[Optimal-discriminator updates from bounded separated initial means]]"]
independent-of: [target, regime]
about: ["[[Generative adversarial networks]]", "[[Mode loss during adversarial training]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

In the GMM-GAN of [[li2018limitations]] with [[Two equal-weight unit-variance Gaussian modes|two equal-weight unit-variance Gaussian modes]], for $\delta>0$ sufficiently small and $C>0$, suppose the data means $\mu^\star$ satisfy $|\mu_i^\star|\le C$ and $|\mu_1^\star-\mu_2^\star|\ge\delta$, and the generator's initial means $\hat\mu^{(0)}$ satisfy the same bounds and separation. Under the optimal-discriminator dynamics — at each step the discriminator is chosen to maximize the game exactly, and the generator takes a gradient step with step size $\eta$ chosen as a polynomial in $1/\delta$ and $\exp(-C^2)$ — after a number of steps $T$ that is also such a polynomial, the total variation distance between the generator and the data is at most $\delta$. The proof keeps the two generator means separated along the trajectory (Lemma 4.5, "No mode collapse"), so the convergence does not pass through a collapsed generator.

> [!notation]
> - $\mu$ — the pair of Gaussian means; $\mu^\star$ is the data's pair and $\hat\mu^{(t)}$ is the generator's pair after $t$ updates.
> - $C$ — a bound on the absolute value of the means in the source's box $B(C)$.
> - $\delta$ — the target total-variation accuracy and the required separation between the two means (distinct uses in the source's theorem).
> - $T$ — the number of optimal-discriminator updates.

```quote
#### Theorem 4.1 .

Fix $\delta>0$ sufficiently small and $C>0$.
Let $\mu^{*}\in\R^{2}$ so that $|\mu^{*}_{i}|\leq C$, and $|\mu^{*}_{1}-\mu^{*}_{2}|\geq\delta$.
Then, for all initial points $\widehat{\mu}^{(0)}$ so that $|\widehat{\mu}^{(0)}_{i}|\leq C$ for all $i$ and so that $|\widehat{\mu}^{(0)}_{1}-\widehat{\mu}^{(0)}_{2}|\geq\delta$, if we let $\eta=\poly(1/\delta,e^{-C^{2}})$ and $T=\poly(1/\delta,e^{-C^{2}})$, then if $\widehat{\mu}^{(T)}$ is specified by the optimal discriminator dynamics, we have $d_{\mathrm{TV}}(G_{\mu^{*}},G_{\widehat{\mu}^{(T)}})\leq\delta$.
```

## Remarks

- The two modes have equal mixing probability and equal variance by assumption, so the result does not test a low-probability mode or an imbalanced mode.
- The convergence is for the optimal-discriminator dynamics, an idealization the source calls computationally difficult for neural networks; it is not a theorem about first-order training.
- The assumption that the two generator means are separated is preserved by the dynamics in Lemma 4.5, whose statement is the source's proof that the analysis avoids mode collapse.
