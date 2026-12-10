---
type: result
summary: On CIFAR-100 and ImageNet, many pairs of a memorized training example and a single test example have a large influence, so memorizing rare subpopulation representatives determines individual test examples.
rigor: empirical
provenance: published
source: "[[feldman2020what]]"
locator: "Section 3.3"
about: ["[[Memorization and the long tail]]"]
architectures: ["[[Convolutional networks]]"]
assumes: ["[[MNIST]]", "[[CIFAR-100]]", "[[ImageNet]]"]
unreported: [algorithm, initialization, objective, regime]
review: draft
---

Let the influence of a training example on a test example be the change in the accuracy on the test example when the training example is removed from the training set, as estimated by the subsampled estimator of [[Subsampled influence values are estimated by a few training runs]]. Then on MNIST, CIFAR-100 and ImageNet, the estimated influences select 35, 1015 and 1641 high-influence pairs of a training example and a test example, with 33, 888 and 1462 unique test examples in them, and on CIFAR-100 and ImageNet 774 and 1298 of those test examples are influenced by a single training example above the threshold of $0.15$. On CIFAR-100, removing the high-influence training examples from the training set and retraining lowers the accuracy on the highly-influenced test examples from $72.14 \pm 1.32\%$ to $45.38 \pm 1.45\%$, and the difference in accuracy on those examples ($2.38 \pm 0.17\%$) is within one standard deviation of the entire difference in accuracy ($2.54 \pm 0.2\%$), so the detected high influences capture the marginal utility of those examples: many memorized training examples determine single test examples, as the source reads it — there is a large number of memorized training examples for which the only benefit of memorization is the large increase in accuracy on individual test examples, which confirms the importance of the subpopulations in the long tail that have unique representatives for the generalization error.

```quote
We compute the estimated influences and select high-influence pairs of examples as described in Sec. 2. Overall we found 35/1015/1641 pairs in MNIST/CIFAR-100/ImageNet. [...] Of those 31/774/1298 are influenced (above the $0.15$ threshold) by a single training example. On CIFAR-100 and ImageNet this confirms the importance of the subpopulations in the long tail that have unique representatives for the generalization error. [...] Next we examine the marginal utility of the training examples in high-influence pairs. [...] Over 100 random runs, the two settings result in $76.06\pm 0.28\%$ and $73.52\pm 0.25\%$ accuracy on the test set, respectively, giving $2.54\pm 0.2\%$ difference. When restricted to the set of highly-influenced test examples $S^{\prime}_{h}$, the two settings have $72.14\pm 1.32\%$ and $45.38\pm 1.45\%$ accuracy, respectively. Note that the difference in accuracy on these examples contributes [...] to the total difference in accuracy. This difference is within one standard deviation of the entire difference in accuracy which means that the high influences that we detected capture the marginal utility of $S_{h}$. This shows that there is a large number of memorized training examples for which the only benefit of memorization is the large increase in accuracy on individual test examples.
```

## Method

The source trains models on MNIST, CIFAR-100 and ImageNet, estimates the influence of every training example on every test example with the subsampled estimator, and selects the pairs whose influence is above a threshold (Section 3.3, Figure 3). For the marginal-utility measurement on CIFAR-100 it trains a ResNet50 model on the full training set and on the training set without the high-influence training examples, over 100 random runs (Section 3.3). The source does not report the architecture or the training procedure for the influence measurements in the main text; the setup is in Appendix B of the source.

## Remarks

- The result is the empirical test the source frames as a prediction of the theory: memorization is necessary because each memorized representative of a rare subpopulation significantly increases the prediction accuracy on its subpopulation, so there should be a substantial number of memorized training examples each of which significantly increases the accuracy on a test example, and most significantly-influenced test examples are influenced by a single training example. The high-influence pairs are exactly those pairs: one memorized training example determines one test example, and removing those training examples removes the accuracy on those test examples.
- The source reports 35, 1015 and 1641 high-influence pairs on MNIST, CIFAR-100 and ImageNet, and says the MNIST results are consistent with it being a much easier dataset with low variation among the examples (in particular, a smaller number of subpopulations) and much larger number of examples per class.
- The source reports the influence estimates for the three datasets without reporting the architecture or the training details in the main text; the setup of the networks is in Appendix B of the source.
