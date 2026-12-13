---
type: definition
kind: object
family: dataset
summary: "A graph dataset on which [[lin2026spectral]] trains graph neural networks of widths 128 and 256, with transductive node classification on the full graph."
axis: data
source: "[[lin2026spectral]]"
locator: "Section 5.3 and Appendix J.2.2"
modality: graph
task: Transductive node classification
review: draft
---

**ogbn-arXiv** is a graph dataset on which the source of [[lin2026spectral]] trains graph neural networks of widths 128 and 256, one of the three width-mismatched asymmetric settings of its Section 5.3. The source reports the training procedure and nothing else of the dataset: training is transductive node classification on the full graph, in the full-batch setup it follows from earlier work on asymmetric networks.

```quote
[...] GIN [100] of widths 128 and 256 on the ogbn-arXiv dataset [101]. [...] For ogbn-arXiv, training is transductive node classification on the full graph, and we follow the full-batch training setup from [37].
```

## Remarks

- The source names the dataset without describing it: what its nodes, edges and labels are is not reported there, so this note gives none. Its size, its label set and its node features are also not reported, so this note gives none.
- The dataset is one of the Open Graph Benchmark; the source cites it as Hu et al. (2020), "Open graph benchmark: datasets for machine learning on graphs" (reference [101]), which this change does not add as a paper note. [37] is Lim et al. (2024), "The empirical impact of neural parameter symmetries, or lack thereof", cited in the source as the origin of the W-Asym construction and of the full-batch setup.