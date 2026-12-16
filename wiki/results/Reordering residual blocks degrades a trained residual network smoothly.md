---
type: result
summary: Swapping randomly chosen pairs of compatible residual blocks in a trained CIFAR-10 residual network raises test error smoothly as the Kendall tau rank correlation between the original and reordered order falls.
rigor: empirical
provenance: published
source: "[[veit2016residual]]"
locator: "Section 4.3 and Figure 5(b)"
assumes: ["[[CIFAR-10]]", "[[Residual connection]]"]
unreported: [initialization, objective, algorithm, regime]
shows: ["[[Layer redundancy]]"]
models: []
architectures: ["[[Convolutional networks]]"]
review: draft
---

In the 54-module residual network of [[veit2016residual]] trained on [[CIFAR-10]], swapping randomly chosen pairs of residual blocks with compatible dimensionality, ignoring downsampling modules, at test time changes the error smoothly: as the Kendall tau rank correlation between the original order and the reordered order falls, the error increases smoothly. The source reports that the network can be reconfigured to some extent at runtime.

```quote
Our previous experiments were only about dropping layers, which have the effect of removing paths from the network. In this experiment, we consider changing the structure of the network by re-ordering the building blocks. This has the effect of removing some paths and inserting new paths that have never been seen by the network during training. In particular, it moves high-level transformations before low-level transformations. To re-order the network, we swap $k$ randomly sampled pairs of building blocks with compatible dimensionality, ignoring modules that perform downsampling. We graph error with respect to the Kendall Tau rank correlation coefficient which measures the amount of corruption. The results are shown in Figure 5 (b). As corruption increases, the error smoothly increases as well. This result is surprising because it suggests that residual networks can be reconfigured to some extent at runtime.
```

## Method

Empirical. The experiment reorders the 54 building blocks of the CIFAR-10 residual network of Section 4.1 at test time by swapping $k$ randomly sampled pairs of blocks with compatible dimensionality, ignoring modules that perform downsampling. The amount of reordering is measured by the Kendall tau rank correlation coefficient between the original and reordered orders, and the source plots error against it in Figure 5(b). The source reports that error rises smoothly as corruption increases.

## Remarks

- The reordering swaps random pairs of blocks, not only neighbouring pairs, and inserts paths that the network never saw during training.
- The source does not report the initialization, the loss or the optimizer in this section beyond citing the standard training strategy of He et al. 2016.
