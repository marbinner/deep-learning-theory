---
type: assumption
summary: The latent bottleneck width is much smaller than the number of features, m much smaller than d.
axis: regime
source: "[[prieto2026from]]"
locator: "Section 3.1"
review: draft
---

The bottleneck width $m$ of the autoencoder is much smaller than the number of features $d$, written $m\ll d$: the representation is strongly compressed.

```quote
Thus, weight decay combined with tight bottlenecks ($m\ll d$) biases even non-linear models toward solutions that exploit low-rank structure, since these can achieve accurate reconstruction with substantially smaller weight norm.
```

## Remarks

The source calls this a tight bottleneck and uses it in both the synthetic experiment, where a bottleneck well below the feature count produces the circular principal-component geometry, and in the weight-decay argument. The condition states a separation of scales; it does not by itself fix a numerical ratio.
