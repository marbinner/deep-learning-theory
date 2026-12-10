---
type: paper
title: "Deep Learning and the Information Bottleneck Principle"
authors: [Naftali Tishby, Noga Zaslavsky]
year: 2015
venue: "2015 IEEE Information Theory Workshop (ITW)"
arxiv: "1503.02406"
doi: "10.1109/ITW.2015.7133169"
summary: "Proposes to analyse a deep network as a Markov chain of representations and to judge its layers by the information bottleneck trade-off between compression and prediction."
review: draft
---

## What it shows

- A feed-forward network is a Markov chain of intermediate representations between the input and the prediction, so the data processing inequality orders the mutual information of the layers with the target and with the input (Section III-A, Eq. (4)).
- Each layer can be placed on the information plane and compared with the optimal information bottleneck curve for some trade-off parameter (Section III-A).
- Finite-sample generalization bounds on the information bottleneck hold in terms of the cardinality of the representation, which the paper uses to argue that compression is necessary for generalization (Section III-B).
- Conjectures, but does not prove, that the optimal architecture and the number of layers correspond to bifurcations of the information bottleneck curve, and that the layers of a trained network follow a path towards that curve (Sections III and IV).

## Limits

- The paper contains no experiment: the path of the layers in the information plane is drawn qualitatively, and the connection between the information bottleneck curve and the architecture is proposed for further work (Section IV).
- The information-theoretic statements are about a known joint distribution; the paper notes that in a real task the distribution is unknown and the quantities have to be estimated from a finite sample (Section III-B).