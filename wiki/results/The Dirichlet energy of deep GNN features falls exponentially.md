---
type: result
summary: "For GCN, GAT and GraphSAGE on the Texas, Cora and Cornell5 graphs, the Dirichlet energy and the mean average distance of the node features fall exponentially with the number of layers."
rigor: empirical
provenance: published
source: "[[rusch2023survey]]"
locator: "Section 3.1, Figure 1"
architectures: ["[[Graph neural networks]]"]
shows: ["[[Oversmoothing (definition)]]"]
quantity: ["[[Dirichlet energy of the node features]]"]
unreported: [data, target, initialization, objective, algorithm]
review: draft
---

On the Texas, Cora and Cornell5 graphs, with the input features of Cora replaced by [[Random node features|standard normal draws]], [[rusch2023survey]] report that the [[Dirichlet energy of the node features|Dirichlet energy]] and the mean average distance of the features of GCN, GAT and GraphSAGE fall exponentially with the number of layers. The $10 \times 10$ grid with one-dimensional uniform random features is an experiment of earlier work that the survey cites, and the survey does not name the architectures measured there. The input and hidden feature dimension is $128$, and the measures are plotted against the number of layers up to $128$. On all three graphs the Dirichlet energy reaches machine precision after at most $64$ layers for the three architectures, while the mean average distance is reported as converging exponentially too; the source reads the exponential convergence of both measures as the models over-smoothing.

```quote
We can see that all three GNN architectures over-smooth, with both layer-wise measures converging exponentially fast to zero for increasing number of layers. Moreover, we observe that this behavior is not just restricted to the structured and regular grid dataset of Rusch et al. (2022), but the same behavior (i.e., exponential convergence of the measures with respect to increasing number of layers) can be seen on all the three real-world graph datasets considered here.
```

## Method

The source propagates features through GCN, GAT and GraphSAGE with the input and hidden dimension set to $128$. The real graphs are Texas (small), Cora (medium) and Cornell5, a Facebook-100 graph (large). The source reports that the original node features of Cora are replaced by independent standard normal draws, because it is interested only in the dynamics of the measures; it does not say what features the other two graphs carry. The Dirichlet energy is computed by its Eq. (2) with the average over nodes, and the mean average distance by its Eq. (4); both are plotted on a logarithmic scale against the number of layers. The survey also cites an earlier experiment on a $10 \times 10$ regular grid with one-dimensional uniform random features, and it does not name the architectures measured there.

## Remarks

This is an observation on these architectures and these graphs at these depths, not a theorem: the source gives no bound and no proof that any of the three architectures contracts the Dirichlet energy. The features that are propagated on Cora are standard normal draws, not the features of the dataset, so the finding there is about the propagation of random features; the source does not report what features the Texas and Cornell5 graphs carry, and it reports no learning task for any of the three. The source reports that the mean average distance is not a node-similarity measure in the sense of its definition and should not be used as one; the Dirichlet energy is the measure on which the observation rests. The weights of the models and what is done with them, including whether they are trained, are not reported, and neither is a target, a loss or an optimizer.