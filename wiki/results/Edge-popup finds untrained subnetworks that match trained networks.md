---
type: result
summary: On CIFAR-10 and ImageNet, a subnetwork of a randomly weighted network found by edge-popup reaches the accuracy of a trained network, without changing any weight.
rigor: empirical
provenance: published
source: "[[ramanujan2020whats]]"
locator: "Sections 3.2 and 4"
about: ["[[Lottery ticket hypothesis]]"]
review: draft
---

Edge-popup assigns a score to every edge of a randomly weighted network, keeps the top $k$ percent of edges by score in the forward pass, and updates the scores with a straight-through gradient estimator while the weights stay fixed. On CIFAR-10, as the randomly weighted network grows wider and deeper, the subnetwork found by edge-popup approaches the accuracy of the same architecture trained normally. On ImageNet, a subnetwork of a randomly weighted Wide ResNet-50 with signed Kaiming constant weights, 30% of the weights and 20.6 million parameters, reaches 73.3% top-1 accuracy, matching a trained ResNet-34 at 73.3%, and a subnetwork of a randomly weighted ResNet-101 with signed Kaiming constant weights reaches 72.3%.

## Method

The weights are drawn from Kaiming normal or signed Kaiming constant distributions and are never updated, including the batch normalization parameters and the first and last layers. The scores are initialized from a Kaiming uniform distribution and optimized with stochastic gradient descent. On CIFAR-10 the experiments use VGG-like Conv-2/4/6/8 networks and five random seeds; on ImageNet they use ResNet-50, Wide ResNet-50 and ResNet-101. The reported ImageNet subnetworks keep 30% of the weights.

## Remarks

The paper states a complementary conjecture to the [[Every dense network contains a winning ticket|lottery ticket hypothesis]]: a sufficiently overparameterized random network contains a subnetwork that is competitive without training. This is an existence and search result for untrained subnetworks, not a proof that a sparse subnetwork can be trained in isolation. The paper reports that the distribution of the random weights matters, and that on ImageNet the subnetworks do not match the full trained model.
