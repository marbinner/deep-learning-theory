---
type: result
summary: Among four networks of one architecture trained from different initializations on ImageNet, some units have a near-perfect counterpart in another network and others have no counterpart above a correlation of 0.5.
rigor: empirical
provenance: published
source: "[[li2016convergent]]"
locator: "Sections 3.1, 4 and 5, Figures 2, 3, 4 and S3"
assumes: ["[[ImageNet]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, algorithm]
shows: ["[[Representational similarity]]"]
review: draft
---

Four networks of the same AlexNet-derived architecture are trained on [[ImageNet]] from four different random initializations, and reach top-1 accuracies of 58.65%, 58.73%, 58.79% and 58.84%. Their units are aligned by the correlation of their activations over the validation set, under both a semi-matching, which lets several units of one network match one unit of the other, and a one-to-one bipartite matching. The most correlated pairs are near-perfect counterparts, whose maximally activating image patches are nearly the same; the least correlated pairs are features that one network learned and the other did not learn in any single unit. The fraction of `conv1` units of one network with no counterpart in the other above a correlation of $0.5$ is 17%, and it rises through the network to 37% for `conv2`, 63% for `conv3` and 92% for `conv4`, before falling to 75% for `conv5`; the average matched correlation is highest in `conv1` and `conv5` and lowest in the middle layers.

```quote
This indicates that some filters in $\mathsf{Net1}$ can be paired up with filters in $\mathsf{Net2}$ with high correlation, but other filters in $\mathsf{Net1}$ and $\mathsf{Net2}$ are network-specific and have no high-correlation pairing in the alternate network, implying that those filters are rare and not always learned. [...] Some features are learned reliably in multiple networks, yet other features are not consistently learned.
```

## Method

The networks follow the AlexNet architecture with the two-GPU group structure removed, five convolutional and three fully connected layers, trained with Caffe on ILSVRC 2012. For each unit of a layer, the activation over the whole validation set is a random variable, and the between-network similarity of two units is the correlation of those two variables; for a convolutional layer the activations at all spatial positions are used. The alignment pairs each unit of one network with the unit of the other that correlates most with it, or with a unique unit under the matching, and the matched correlations are averaged. Replacing the correlation by an estimate of mutual information, from histograms over 60,000 activation samples, gives qualitatively the same alignment: seven of the eight best matched pairs of `conv1` units are unchanged.

The source reports neither the distribution of the initializations, nor the training loss, nor the optimizer, so those parts of the setup are not conditions here.

## Remarks

- The source compares units only within the same layer and only between networks of the same architecture, and it uses one architecture and one dataset ([[li2016convergent]], Section 2).
- The authors read the pattern as a code that is neither local nor fully distributed: units that match one-to-one suggest a local code, and units that only a few units of the other network predict suggest a slightly distributed one (Section 4).
- The comparison is between units, not between the similarity matrices of two layers, so this result is about the finest granularity at which two networks can be said to agree.
