---
type: paper
title: "Learning Multiple Layers of Features from Tiny Images"
authors: [Alex Krizhevsky]
year: 2009
venue: Technical report
url: https://www.cs.toronto.edu/~kriz/learning-features-2009-TR.pdf
summary: Trains generative models of small colour images, and describes how the labelled image sets CIFAR-10 and CIFAR-100 were collected.
review: draft
---

## What it shows

- Describes the collection of two sets of labelled images, [[CIFAR-10]] with 6,000 examples of each of 10 classes and [[CIFAR-100]] with 600 examples of each of 100 other classes (Section 3.1).
- Reports that object recognition on CIFAR-10 is improved by first training a layer of features on a large set of unlabelled small images.

## Limits

All of the report's experiments use CIFAR-10: it says that CIFAR-100 had only just been completed.
