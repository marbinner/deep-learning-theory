---
type: result
summary: On CIFAR-10 with a SmallCNN, functions sampled from four kinds of subspace built around one trained solution stay in the prediction-space neighbourhood of that solution, and do not overlap the functions of an independently trained run.
rigor: empirical
provenance: published
source: "[[fort2019deep]]"
locator: "Section 4.2 and Figure 4"
assumes: ["[[CIFAR-10]]", "[[Adam]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective]
uses: ["[[Ensemble predictor]]"]
about: ["[[Deep ensembles]]"]
review: draft
---

On [[CIFAR-10]], with a SmallCNN trained with [[Adam]], [[fort2019deep]] build four kinds of subspace around one trained solution $\theta_0$ — random subspace sampling, a dropout subspace, a diagonal Gaussian built from the statistics of the recent training iterations, and a low-rank Gaussian from the top principal components of those iterations — and sample functions from each. In a t-SNE plot of the validation predictions of the checkpoints of three randomly initialized runs and of the samples of the four subspaces built around one of them, the subspace samples stay in the prediction-space neighbourhood of the run they were built around: "truly different functions are not sampled", in the source's words, and while some subspaces are more diverse, they still do not overlap the functions of another randomly initialized trajectory. The functions an ensemble of independent runs averages over are therefore not the functions these subspaces sample.

```quote
Figure 4: Results using SmallCNN on CIFAR-10:
t-SNE plots of validation set predictions for each trajectory along with four different subspace generation methods (showed by squares), in addition to 3 independently initialized and trained runs (different colors). As visible in the plot, the subspace-sampled functions stay in the prediction-space neighborhood of the run around which they were constructed, demonstrating that truly different functions are not sampled.
```

## Method

The measurement is the t-SNE plot of Figure 4 of the source: the softmax predictions on a set of validation examples from the checkpoints of three randomly initialized training runs, and from samples of the four subspace methods built around one of those runs, reduced to two dimensions. The subspace methods are the four of Section 4.2: random direction sampling from $\theta_0$, dropout with a randomly chosen keep probability at $\theta_0$, a diagonal Gaussian with the per-parameter mean and standard deviation of the recent weight vectors, and a low-rank Gaussian from the top principal components of those vectors. The architectures are the SmallCNN and ResNet20v1 of Section 3; the network of the figure is the SmallCNN, trained for 10 epochs with [[Adam]], batch size 128 and dropout 0.1.

## Remarks

- The observation is a visual comparison in a t-SNE plot, as the source reports it; no number is attached to "stay in the neighbourhood", and the disagreement fraction of the source measures the same thing numerically elsewhere (Section 4.3, Figure 6).
- The source states the result as evidence for its hypothesis that independent initializations explore different modes in function space while subspace sampling clusters within one mode; the statement here reports the measurement of Section 4.2 and not the hypothesis.
- The four subspace methods are approximations to a posterior or a trajectory built around one solution; the statement does not say that no subspace method can leave the neighbourhood of its solution, only that these four do not on this network and dataset.
- This is an observation about [[Convolutional networks]] on CIFAR-10 at the sizes of the source, not a theorem about deep networks in general.