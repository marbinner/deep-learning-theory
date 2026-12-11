---
type: result
summary: "Wide ResNets trained to interpolation on binary SVHN with label noise have a test error that stays above the error of the best possible classifier as the sample size grows: their overfitting is tempered, not benign."
rigor: empirical
provenance: published
source: "[[mallinar2022benign]]"
locator: "Section 4.2, Figure 7"
assumes: ["[[SVHN]]", "[[Interpolation of the training data]]", "[[Uniform label noise]]"]
unreported: [initialization, objective, algorithm, regime]
shows: ["[[Tempered overfitting]]"]
about: ["[[Tempered and catastrophic overfitting]]"]
uses: ["[[Noise profile]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Train a Wide ResNet on a binary version of SVHN, distinguishing the digit `0` from the digit `1`, with a fraction of the training labels flipped uniformly at random, and train it to interpolation, so that the network fits every training label. For each of several training-set sizes, plot the test error of the trained network against the fraction of flipped labels: the curve is the [[Noise profile]] of the procedure. The source reports that as the training set grows the profile converges to a limiting curve that is not zero: the test error stays at a positive value that grows with the noise, instead of tending to the error of the best classifier. The same experiment with the network stopped early instead of trained to interpolation gives a profile that tends to zero as the training set grows, which is [[Benign overfitting]].

```quote
Figure 7: Early-stopped DNNs exhibit fairly benign fitting, while DNNs trained to interpolation exhibit tempered overfitting. We show noise profiles for ResNets trained on Binary SVHN (0/1 digit classification). (a) With early stopping, noise profiles approach zero test error as $n$ increases, even with finite label noise, indicating benign fitting. (b) When training to interpolation, noise profiles converge to a limiting, roughly linear curve as $n$ increases, indicating tempered fitting.
```

## Remarks

- This is an empirical finding, not a theorem: the source's own Limitations section says that its results for deep neural networks are entirely empirical, on datasets of at most moderate size.
- The limiting profile of the interpolating networks is roughly linear in the noise level, which the source notes is not what a profile has to look like and was left unexplained; in the regression setting of [[A power-law kernel spectrum is tempered with a fixed excess]] the profile is a line whose slope is the exponent of the kernel spectrum, smaller than the slope one in classification.
- The source reads the tempered profile of the interpolating MLPs on the synthetic sphere task (Figure 6(b)) as heuristically consistent with the power-law NTK spectra of wide ReLU networks in the NTK regime, and the benign profile of the early-stopped networks with the result of Ji et al. (2021) that certain wide and shallow ReLU MLPs are consistent when early-stopped; neither reading is proved here.
- The source reports the same contrast on two-class and ten-class CIFAR-10 with interpolating ResNets, and on a three-layer multilayer perceptron trained on a constant function with inputs on a sphere, where even slight label noise leaves the interpolating network away from the target.
- The noise of this experiment is added to the training labels on top of whatever noise the source distribution has, which is what [[Uniform label noise]] describes; the limit the profile is read at is the limit of the sample size of the experiment, as [[Sample size tending to infinity]] says.