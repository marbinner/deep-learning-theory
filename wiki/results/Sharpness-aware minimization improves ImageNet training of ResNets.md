---
type: result
summary: On ImageNet, training ResNets of 50, 101 and 152 layers with sharpness-aware minimization lowers the top-1 test error at every epoch count tried, and keeps improving where the standard training overfits.
rigor: empirical
provenance: published
source: "[[foret2021sharpness]]"
locator: "Section 3.1 and Table 2"
about: ["[[Sharpness-aware minimization]]"]
assumes: ["[[ImageNet]]", "[[Sharpness-aware minimization (definition)]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [objective, initialization, regime]
review: draft
---

On [[ImageNet]], ResNets of 50, 101 and 152 layers are trained with the standard recipe of the source — batch size 4,096, initial learning rate 1.0 with a cosine schedule, stochastic gradient descent with momentum 0.9, label smoothing 0.1 and weight decay 0.0001 — with and without [[Sharpness-aware minimization (definition)|sharpness-aware minimization]] at the fixed radius $\rho = 0.05$. Sharpness-aware minimization lowers the top-1 test error in all nine model-and-epoch settings of Table 2; the top-1 error of ResNet-152 falls from 20.3% at 200 epochs of standard training to 18.4% at 400 epochs with sharpness-aware minimization, as the source states it. The paper reports that the standard procedure generally overfits as training extends from 200 to 400 epochs, while training with sharpness-aware minimization keeps improving over the same stretch.

```quote
As seen in Table 2, SAM again consistently improves performance, for example improving the ImageNet top-1 error rate of ResNet-152 from 20.3% to 18.4%. Furthermore, note that SAM enables increasing the number of training epochs while continuing to improve accuracy without overfitting. In contrast, the standard training procedure (without SAM) generally significantly overfits as training extends from 200 to 400 epochs.
```

## Method

Each row of Table 2 is a mean and a 95% confidence interval over five independent runs of the same model and epoch count. Images are resized and cropped to 224-pixel resolution and normalized, as in the prior work the source follows. The radius $\rho = 0.05$ is fixed before the runs, from a grid search on a ResNet-50 trained for 100 epochs; the paper reports the ImageNet numbers at that radius in Appendix C.3. Training runs on a Google Cloud TPUv3 for up to 400 epochs.

## Remarks

- The improvement is measured on the three ResNet depths the source trains; the paper does not test other architectures on ImageNet.
- The comparison holds the base recipe fixed and changes only the optimizer setting; the paper does not prove that lower loss sharpness causes the improvement.
- The sentence about overfitting is the paper's reading of its own table. In the table, the standard training's top-1 error falls from 22.3% at 200 epochs to 20.9% at 400 for ResNet-50, and rises for ResNet-101 and ResNet-152; the sharpness-aware runs improve at every epoch count.
- The source does not name the loss function it trains with; the objective is therefore not recorded here.
