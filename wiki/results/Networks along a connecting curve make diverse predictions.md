---
type: result
summary: An ensemble of 50 networks sampled on a curve between two trained ResNet-164 networks matches an ensemble of three independently trained networks, so the points on the curve are not copies of the endpoints.
rigor: empirical
provenance: published
source: "[[garipov2018loss]]"
locator: "Section 4 and Appendix A.6"
about: ["[[Mode connectivity]]"]
uses: ["[[Connecting curve between two parameter vectors]]"]
review: draft
---

[[garipov2018loss]] train a one-bend polygonal chain between two independently trained ResNet-164 networks on CIFAR-100, and form an ensemble of the 50 networks at equally spaced points on the curve. Its test error is 21.03%. The ensemble of the two endpoints has test error 22.0%, and an ensemble of three independently trained networks has 21.01%. After temperature scaling, which corrects the overconfidence of the networks away from the three points that define the curve, the curve ensemble reaches 20.7% (Appendix A.6).

The authors conclude that the points along the curve make predictions that differ from those of the endpoints, so the curves are not only a reparametrization of the endpoint networks, such as a rescaling on either side of a ReLU (Section 4).

## Method

The curve is the one-bend polygonal chain of [[connecting curve between two parameter vectors]], found as in [[Independently trained networks are joined by curves of nearly constant loss]]. The ensemble combines the predictions of the 50 networks on the curve. The paper applies temperature scaling to the logits of the networks before ensembling. The numbers are from CIFAR-100 with ResNet-164 and a single curve.

## Remarks

The paper also reports that two networks from the same Fast Geometric Ensembling run disagree on 14.57% of the test examples, against 19.97% for two independently trained ResNet-164 networks on CIFAR-100 (Section 6). That comparison is about networks collected near one trained solution — FGE starts from the weights of a trained network and runs short learning-rate cycles on it — and not about points on a connecting curve.
