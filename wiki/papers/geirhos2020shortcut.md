---
type: paper
title: "Shortcut learning in deep neural networks"
authors: [Robert Geirhos, Jörn-Henrik Jacobsen, Claudio Michaelis, Richard Zemel, Wieland Brendel, Matthias Bethge, Felix A. Wichmann]
year: 2020
venue: "Nature Machine Intelligence"
arxiv: "2004.07780"
doi: 10.1038/s42256-020-00257-z
summary: "A perspective that gathers the failures of deep learning under one name, shortcut learning, gives a taxonomy of decision rules separating shortcut solutions from intended ones, and recommends out-of-distribution tests."
review: draft
---

## What it shows

- Gives a taxonomy of decision rules — all possible rules, training solutions, i.i.d. test solutions and intended solutions — in which a shortcut is a feature that helps on i.i.d. test data but fails on out-of-distribution tests. See [[Shortcut feature (definition)]].
- Reports the toy example of Figure 2 and its method details in Appendix A: a fully connected network trained to separate stars from moons learns to classify by the location of the object, reaches 100% training accuracy and about chance accuracy, 51.0%, when the test images randomize the location. See [[A fully connected network on stars and moons classifies by location and fails when location is randomised]].
- Collects examples of shortcuts across computer vision, natural language processing, reinforcement learning and algorithmic decision-making, and argues that adversarial examples can at least partly be read as a consequence of shortcut learning.
- Attributes the ease of learning shortcuts to the inductive bias of the model — architecture, training data, loss function and optimisation together — and draws an analogy with the Principle of Least Effort in linguistics.
- Recommends out-of-distribution generalisation tests as a standard practice, a "Morgan's Canon for machine learning" for interpreting results, and the study of what makes a solution easy to learn.

## Limits

This is a perspective article: it surveys and frames, it does not report new experiments. The toy example is the paper's own, and it is one architecture on one synthetic two-class dataset; the texture-versus-shape and dataset-bias examples it reports are cited from other papers that it does not itself analyse. Its recommendations are positions, not results with a setting.