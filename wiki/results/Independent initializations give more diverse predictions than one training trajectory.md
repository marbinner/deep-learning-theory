---
type: result
summary: In convolutional networks on CIFAR-10, the final networks from different random initializations disagree far more in their predictions than the checkpoints of a single training run.
rigor: empirical
provenance: published
source: "[[fort2019deep]]"
locator: "Section 4.1 and Figures 2 and 3"
assumes: ["[[CIFAR-10]]", "[[Adam]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective]
uses: ["[[Ensemble predictor]]"]
about: ["[[Deep ensembles]]"]
review: draft
---

In convolutional networks trained on [[CIFAR-10]] — a SmallCNN and a ResNet20v1 (Section 4.1, Figures 2 and 3) — the final networks from different random initializations make far more different predictions than the checkpoints along any one training run. The source measures two things: the fraction of points on which two networks predict different labels, and the cosine similarity of their weight vectors. The weight vectors from two different initializations are essentially orthogonal, while their predictions are about as dissimilar as any other pair (Section 4.1, Figure 3); checkpoints along one trajectory remain similar both in weights and in predictions.

The distinction matters for what an ensemble of independently trained networks averages over: the members are not slightly perturbed copies of one solution, but functions that disagree on a substantial fraction of the inputs.

```quote
We observe that the checkpoints along a trajectory are largely similar both in the weight space and the function space.
Next, we evaluate how diverse the final solutions from different random initializations are.
The functions from different initialization are different, as demonstrated by the similarity plots in
Figure 3. Comparing this with Figures 2(a) and 2(b), we see that functions within a single trajectory exhibit higher similarity and functions across different trajectories exhibit much lower similarity.
```

## Method

The observation is made on the CIFAR-10 runs of the source with a SmallCNN, whose channel widths are 16, 32 and 32 and which is trained for 10 epochs, and with a ResNet20v1 trained for 200 epochs; these are the two architectures of Figures 2 and 3. A MediumCNN, with widths 64, 128, 256 and 256 trained for 40 epochs, is trained in the same setup and appears in the later figures of the source, not in the comparison of Section 4.1. The optimizer is [[Adam]] for the CIFAR networks; the batch size is 128 and dropout 0.1 for SmallCNN and MediumCNN; the learning rate starts at $1.6 \times 10^{-3}$ and is halved every 10 epochs for the weight-space and prediction-space similarity measurements, and the ResNet uses the data augmentation and learning-rate schedule of the Keras example. Diversity is the fraction of points on which two networks predict different labels; weight-space similarity is the cosine similarity of the parameter vectors. The comparison of trajectories is made on the checkpoints of a single run and on the final solutions of different runs.

## Remarks

- The paper states the observation and reports it in figures; the numbers behind Figures 2 and 3 are not in a table, so the statement above reports the direction of the effect and not a value.
- The source reports the same separation between independently initialized solutions and within-trajectory or subspace samples on CIFAR-100 and ImageNet in its diversity–accuracy plots (Section 4.3, Figure 7). The statement here is the comparison of independent initializations against one trajectory on CIFAR-10.
- The source writes the disagreement fraction as `d_{\mathrm{diff}}` in its appendix; the statement uses words because it reports no number.
- This is an observation about [[Convolutional networks]] on CIFAR-10, not a theorem about deep networks in general.