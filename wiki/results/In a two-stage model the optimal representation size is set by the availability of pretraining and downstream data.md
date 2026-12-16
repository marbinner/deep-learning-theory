---
type: result
summary: "In a solvable two-stage model of pretraining and probing, maximal compression of the representation is optimal when pretraining data is abundant and downstream data scarce, and near-full representations otherwise."
rigor: proved
kind: theorem
provenance: published
source: "[[njaradi2026optimal]]"
locator: "Theorem 2, Corollaries 1 and 2, Section 4.1"
assumes: ["[[Feature, pretraining and downstream sizes in a proportional limit]]", "[[Independent Gaussian spiked covariances for pretraining and downstream]]", "[[Linear probing (definition)]]", "[[Linear predictor]]", "[[Gaussian label noise]]", "[[Squared loss]]"]
independent-of: [initialization]
models: ["[[Spiked covariance model]]"]
quantity: ["[[Effective rank of a covariance]]"]
review: draft
---

Let $p$ features be learned on $n_{\mathrm{u}}$ unlabelled samples from a spiked covariance, compressed by PCA onto $m$ directions, and read out by linear regression on $n_{\mathrm{l}}$ labelled samples from a second spiked covariance, in the proportional limit of [[Feature, pretraining and downstream sizes in a proportional limit]]. The estimation, generalisation and training errors then have exact asymptotic expressions as functions of the retained fraction $\alpha = m/p$, the two aspect ratios, the spike strengths, the task alignments and the signal-to-noise ratio, and the retained fraction that minimises the generalisation error depends on the data regime. With abundant pretraining and scarce downstream data the optimum is maximal compression, $\alpha^\star$ small, while with limited pretraining or abundant downstream data it is near one, and the phase boundaries between the regimes are explicit curves in the $(n_{\mathrm{u}}, n_{\mathrm{l}})$ plane (Corollaries 1 and 2).

```quote
Our results show that pretrained representations strongly influence downstream generalisation, and we characterize the optimal representation size across data regimes. With abundant pretraining but scarce downstream data, maximally compressed representations are optimal, whereas with limited pretraining data, higher-dimensional representations generalise better.
```

> [!notation]
> - $\alpha^\star$ — the value of $\alpha$ that minimises the generalisation error, in the setting of [[Feature, pretraining and downstream sizes in a proportional limit]].

## Remarks

- The theorem is the combination of Theorem 2 (the asymptotic generalisation error) with Corollaries 1 and 2 (the phase boundaries): for $\gamma_{l} > 1$ the generalisation error shows a double descent in $\alpha$ with competing minima at large and small $\alpha$, and the boundary between the two is approximated by comparing the error at the two endpoints; for $\gamma_{l} < 1$ the boundary is the point at which $\alpha = 1$ loses local stability.
- The trade-off with pretraining and supervision is stated at the end of Section 4.1, before Section 4.2; the paper's own pointer at the end of Section 4.2 gives the $\gamma_{u} \to 0$ limit to Corollary 3, while the heading of Corollary 4 also says $\gamma_{u} \to 0$ and its statement is the shared-spike simplification and the transition curves. The companion result [[Additional unlabelled data can buy more downstream generalisation than additional labelled samples]] owns the trade-off claim.
- Increasing the signal-to-noise ratio shrinks the region where compression is beneficial, and increasing the spike strength or the task-spike alignment expands it: a weak spike is hard to estimate, low alignment reduces the relevance of the pretraining structure, and a high signal-to-noise ratio makes the downstream task easy to learn from scratch.
- The source validates the predictions in autoencoders and in linear probing of pretrained transformers, where PCA on the representation improves downstream linear probing on the sst2 task of the GLUE benchmark.
- The optimal dimensionality is determined by the amount of pretraining and downstream data, the task signal-to-noise ratio, the strength of the structure in the inputs, and the alignment between the task-relevant signal and the dominant covariance directions.