---
type: result
summary: "A fully connected network trained to separate stars from moons classifies by the location of the object and reaches chance accuracy when the test images randomise the location; a convolutional network reaches 100% on both."
rigor: empirical
provenance: published
source: "[[geirhos2020shortcut]]"
locator: "Section 3 and Appendix A"
shows: ["[[Shortcut learning]]"]
uses: ["[[Shortcut feature (definition)]]"]
unreported: [initialization, regime]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
review: draft
---

Train a three-layer fully connected network on a dataset of stars and moons in which the stars are always in the top-right and bottom-left quarters of the image and the moons in the top-left and bottom-right quarters, and test it on images in which the location is randomised over the whole image: the network reaches 100% accuracy on the training set and 51.0%, chance level, on the test set. It learned the [[Shortcut feature|shortcut]] of classifying by location, which was correlated with the category in the training and in the i.i.d. test set but not in the randomised one. A convolutional network trained on the same data reaches 100% on the training set and 100% on the test set: the convolution keeps it from taking this shortcut by design, since a local filter cannot see the location of the object.

```quote
A convolutional (rather than fully connected) network would be prevented from taking this shortcut by design. [...] trained on this dataset, however, learns a location-based rule (see Figure 2). In this case, the network has used a shortcut feature (the blue area in Figure 3): a feature that helps to perform well on i.i.d. test data but fails in o.o.d. generalisation tests.
```

## Method

Two easily distinguishable shapes, a star and a moon, are placed on a $200 \times 200$ canvas. The training set has 4000 images, 2000 of each shape: stars in the top-right and bottom-left quarters, moons in the top-left and bottom-right quarters. The test set has 1000 images of each shape with the position randomised over the full canvas. The classifiers are trained for five epochs with batch size 100 on the training set and evaluated on the test set, with cross-entropy loss and Adam at learning rate $10^{-5}$. The fully connected network is a three-layer ReLU multilayer perceptron with 1024 units per layer and two output units; it reaches 100% training accuracy and 51.0% test accuracy. The convolutional network has three convolutional layers with 128 channels, stride 2 and $5 \times 5$ filters, interleaved with ReLU nonlinearities, a global average pooling and a linear readout; it reaches 100% on train and test. The code is available from the source.

## Remarks

- The dataset is the paper's own toy example, built so that location is a perfect shortcut: it is correlated with the category in every i.i.d. sample and carries no information once the location is randomised. The finding is that a fully connected network trained by standard practice finds it anyway, not that this dataset is unusual.
- The two networks differ in what they can see: a convolution with a local filter and a global pooling is invariant to the location of the object by construction, which is why it cannot take the shortcut. The fully connected network has no such invariance.
- The test is one run of one architecture on one synthetic dataset; the source does not report a distribution of test accuracies over seeds or the variance across runs.
- The intended solution — classify by shape — is what a human would do, and the source notes that the difference between the intended and the shortcut solution is not something the network can infer from the training data: both rules solve the i.i.d. test set equally well.