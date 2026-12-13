---
type: paper
title: "Understanding Neural Networks via Feature Visualization: A survey"
authors: [Anh Nguyen, Jason Yosinski, Jeff Clune]
year: 2019
venue: "Chapter 4 in Explainable AI: Interpreting, Explaining and Visualizing Deep Learning, Lecture Notes in Computer Science, Springer, 2019 (arXiv:1904.08939)"
arxiv: "1904.08939"
summary: A survey of activation maximization — synthesizing the inputs that most activate a unit — covering the objective, the image priors, a probabilistic reading of the method, and its applications and limitations.
review: draft
---

## What it shows

- Takes its name from Olah, Mordvintsev and Schubert's Distill article on the subject, which it cites as the reference for calling activation maximization "feature visualization" (reference [32], Section 1); that article is [[olah2017featurevis]].
- Formulates activation maximization as the optimization problem of finding the input that maximizes the activation of a unit in a frozen classifier, solved by gradient ascent on the input with the parameters held fixed (Equation 1 and Section 1). The paper writes the maximizer $x^{\star}$ and the activation of the unit $i$ in layer $l$.
- Reports that maximizing the activation without an image prior yields uninterpretable high-frequency images, or, from a real starting image, adversarial examples, and that these early visualizations informed adversarial attack and defense research (Section 1).
- Reviews the hand-designed priors that make the images human-recognizable — weight decay as a Gaussian prior, blur, total variation, jitter, rotate and scale, patch priors — and the deep generator network prior of DGN-AM, under which the update rule takes steps along the gradient of the unit's activation in the generator's latent space plus a step toward realistic images under a prior on the code (Sections 2 and 3).
- Gives a probabilistic reading of activation maximization as sampling from a generative model composed of an image prior and the recognition network being visualized, in which the log-of-softmax gradient is the correct term for selective stimuli, and in which DGN-AM and the PPGN sampler are instances with different priors (Section 4).
- Reviews the applications of activation maximization: visualizing output units of new tasks, hidden units, groups of units and training-time feature evolution, synthesizing videos, debugging colour-space bugs, conditioning on sentences and segmentation maps, and reconstructing stimuli for biological neurons (Section 5).
- Lists the open challenges: comparing features across models needs a prior general enough to avoid bias, no rigorous evaluation of activation maximization methods exists, a powerful prior risks attributing to the network what came from the prior itself, and concepts can be distributed beyond single neurons (Section 6).

## Limits

- The survey covers activation maximization on image classifiers and video models; it says nothing about language models.
- Its probabilistic reading is a re-interpretation of existing algorithms under one framework, and it reviews methods whose images are judged qualitatively; the paper states that a rigorous evaluation of activation maximization methods is an open problem.