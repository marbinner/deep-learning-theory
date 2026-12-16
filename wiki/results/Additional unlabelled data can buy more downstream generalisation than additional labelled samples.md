---
type: result
summary: "In the same two-stage model there is a broad interior region of the phase diagram where additional unlabelled pretraining samples reduce the downstream generalisation error more than additional labelled samples."
rigor: proved
kind: theorem
provenance: published
source: "[[njaradi2026optimal]]"
locator: "Section 4.1, Section 4.2, Corollaries 3 and 4"
assumes: ["[[Feature, pretraining and downstream sizes in a proportional limit]]", "[[Independent Gaussian spiked covariances for pretraining and downstream]]", "[[Linear probing (definition)]]", "[[Linear predictor]]", "[[Gaussian label noise]]", "[[Squared loss]]"]
independent-of: [initialization]
models: ["[[Spiked covariance model]]"]
review: draft
---

Let $p$ features be learned on $n_{\mathrm{u}}$ unlabelled samples and read out by linear regression on $n_{\mathrm{l}}$ labelled samples in the setting of [[In a two-stage model the optimal representation size is set by the availability of pretraining and downstream data]]. At the optimal representation size, the marginal reduction in the generalisation error from one more unlabelled sample exceeds that of one more labelled sample over a broad interior region of the $(n_{\mathrm{u}}, n_{\mathrm{l}})$ phase diagram, spanning moderate to large $n_{\mathrm{u}}$ and increasing $n_{\mathrm{l}}$: the trade-off between pretraining and supervision is explicit, and in this region additional pretraining data buys more than additional labelled data.

```quote
In particular, there exists a broad interior region of the phase diagram—spanning moderate to large $n_{u}$ and increasing $n_{l}$—in which additional pretraining data yields larger reductions in generalisation error than labelled samples.
```

> [!notation]
> - $\alpha^\star$ — the value of $\alpha$ that minimises the generalisation error, in the setting of [[Feature, pretraining and downstream sizes in a proportional limit]].
> - $\gamma_{u}$ — the aspect ratio $p/n_{\mathrm{u}}$ of the pretraining dataset, in that setting.

## Remarks

- The statement is the second part of the trade-off result of the source, stated at the end of Section 4.1 and quantified by comparing the error at the optimal $\alpha^\star$ as each sample size grows.
- The limit of infinite pretraining data, $\gamma_{u} \to 0$, is a regime reminiscent of modern pretraining datasets, where the errors and phase boundaries become independent of $\gamma_{u}$: the paper's pointer at the end of Section 4.2 gives the precise expressions of that limit to Corollary 3, and the heading of Corollary 4 also says $\gamma_{u} \to 0$ while its statement is the shared-spike simplification and the transition curves.