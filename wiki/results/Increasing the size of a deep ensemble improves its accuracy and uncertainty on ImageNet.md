---
type: result
summary: On ImageNet with an Inception network, adding independently trained networks to an ensemble lowers top-1 and top-5 error and improves the negative log likelihood and the Brier score.
rigor: empirical
provenance: published
source: "[[lakshminarayanan2017simple]]"
locator: "Section 3.4 and Table 5"
assumes: ["[[ImageNet]]", "[[Proper scoring rule]]", "[[Adam]]", "[[Torch default initialization]]"]
architectures: ["[[Convolutional networks]]"]
quantity: ["[[Classification error]]"]
about: ["[[Deep ensembles]]"]
review: draft
---

On [[ImageNet]], with an Inception network, the source trains $M$ networks from different random initializations and averages their predicted probabilities, which is the [[Ensemble predictor|ensemble]] of the definition. As $M$ grows from 1 to 10, the top-1 error falls from 22.166% to 18.675% and the top-5 error from 6.129% to 4.364%; the negative log likelihood falls from 0.959 to 0.789 and the Brier score from $0.317 \times 10^{-3}$ to $0.275 \times 10^{-3}$ (Table 5). The source reports that both the accuracy and the quality of the predictive uncertainty improve significantly as the ensemble grows (Section 3.4).

```quote
Finally, we evaluate on the ImageNet (ILSVRC-2012) dataset [51] using the inception network [56]. Due to computational constraints, we only evaluate the effect of ensembles on this dataset. The results on ImageNet (single-crop evaluation) are shown in Table 5. We observe that as $M$ increases, both the accuracy and the quality of predictive uncertainty improve significantly.
```

## Method

The measurement is on the ImageNet classification task with the Inception network of the source, single-crop evaluation, and an ensemble of up to ten networks. The networks are trained with a [[Proper scoring rule|proper scoring rule]]; the paper's default is a batch size of 100 and [[Adam]] with a fixed learning rate of 0.1 (Section 3.1), and the networks start from the default weight initialization of Torch. The metrics are the top-1 and top-5 classification error, the negative log likelihood and the Brier score, each reported as a function of the number of networks in the ensemble (Table 5). The reported values are the numbers in that table.

## Remarks

- The table is the source's Table 5; in the rendering of the paper that this wiki read, it appears beside the caption of Figure 4.
- The evaluation is single-crop, as the source says, and this experiment reports no other evaluation of the ensemble.
- The source presents the method as one for predictive uncertainty; the statement reports the classification error as well as the negative log likelihood and the Brier score, which are the two measures of uncertainty in the table.
- The result is an observation on one architecture and one data set. It does not say that the error of an ensemble falls at every $M$ or that the ensemble is calibrated in the sense of the expected calibration error; those are not measured in Table 5.
- The paper trains the networks independently from random initializations; bootstrap samples are not used, and the source reports that bagging hurt performance in its experiments (Section 2.4).