---
type: result
kind: theorem
summary: Under parallel embeddings, an exponential temperature parameterization and a positive margin, the modality gap of gradient flow on the contrastive loss closes no faster than one over the log squared.
rigor: proved
provenance: published
source: "[[yaras2026explaining]]"
locator: "Theorem 3.2"
assumes: ["[[Parallel embeddings of the two modalities]]", "[[The margin between matched and mismatched pairs stays positive]]"]
independent-of: [initialization]
about: ["[[Learning from noisy pairs]]"]
review: draft
---

Consider contrastive training of two encoders on $n$ pairs, with the embeddings of the two modalities constrained to parallel hyperplanes, the inverse temperature parameterized as $\beta(\nu) = \exp(\nu)$ with $\nu$ learnable, and the margin between matched and mismatched pairs bounded below by a positive constant $\overline{\alpha}$ throughout training. If the initial inverse temperature $\beta_0$ is sufficiently large, then the modality gap $\Delta$ — the distance between the centers of the two modalities — satisfies

$$\Delta(t) \;\geq\; \Omega\!\left(\frac{1}{\log(t)^2}\right) \quad \text{for all } t \geq 0,$$

so the gap closes exceedingly slowly and closing it would require an impractically long training time (Theorem 3.2).

> [!notation]
> - $\Delta$ — the modality gap: the distance between the centers of the two modalities in the shared embedding space.
> - $\beta$ — the inverse temperature: $\beta(\nu) = \exp(\nu)$, with $\nu$ a learnable parameter.
> - $\nu$ — the learnable parameter of the inverse temperature.
> - $\overline{\alpha}$ — the positive margin: the minimum gap between matched and mismatched pairs, assumed for all $t \geq 0$.
> - $\beta_0$ — the initial inverse temperature.

```quote
Theorem 3.2. Based on the problem setup in Section 2, consider the gradient flow dynamics (4) for solving (3). [...] and assume that the margin satisfies $\alpha({\bm{Z}}(t))\geq\overline{\alpha}$ for all $t\geq 0$ for some $\overline{\alpha}>0$. Then modality gap $\Delta$ satisfies [...] (7)
```

## Proof

The source proves Theorem 3.2 in Appendix B.3, via the relation between the rates of change of the gap parameter $\gamma$ and the inverse temperature $\beta$ of Lemma 3.1, and an integration of the gradient-flow equation for $\gamma$.

## Remarks

- The rate depends on the choice $\beta(\nu) = \exp(\nu)$: changing the parameterization or scheduling the temperature changes the convergence rate (Section 3.1, Appendix C).
- The positive margin assumption is primarily for analytical purposes; the source says it "can be relaxed in practice", since the bound's conclusion is verified in experiments with many mismatched pairs (Section 3.1).
- The parallel-embedding assumption can be broken to mitigate the gap, which the source uses as a mitigation strategy (Section 4).
- The theorem is not about the fraction of mismatched pairs: it holds under a positive margin whatever the fraction may be, and says nothing about when training with mismatched pairs stops working.