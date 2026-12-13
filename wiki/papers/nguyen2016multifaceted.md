---
type: paper
title: "Multifaceted Feature Visualization: Uncovering the Different Types of Features Learned By Each Neuron in Deep Neural Networks"
authors: [Anh Nguyen, Jason Yosinski, Jeff Clune]
year: 2016
venue: arXiv preprint
arxiv: "1602.03616"
summary: Finds that activation maximization images hide the multiple facets of a neuron, and uncovers them by initializing the optimization from the mean image of a cluster of the training images that activate the unit.
review: draft
---

## What it shows

- Observes that neurons are multifaceted feature detectors, firing in response to many types of images, and that activation maximization images constructed without regard for the facets produce inappropriate mixes of colours, parts, scales and orientations (Abstract).
- Introduces an algorithm that synthesizes a separate visualization for each type of image that activates a neuron, by initializing the activation maximization from the mean image of a cluster of the training images that activate the unit (Sections 2.2 and 2.3).
- Reports that the algorithm synthesizes qualitatively different images that activate the same neuron: differently coloured objects, objects from different perspectives, and objects in different numbers, for example inside and outside views of a movie theater for one class neuron (Section 3.1).
- Introduces a center-biased regularization that updates the center pixels of the image more than the edge pixels during activation maximization, and reports that its own two methods — multifaceted visualization and center-biased regularization — produce state-of-the-art results in the interpretability of the images obtained by activation maximization (Sections 2.4 and 3.3).