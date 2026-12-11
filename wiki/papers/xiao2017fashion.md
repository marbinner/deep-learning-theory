---
type: paper
title: "Fashion-MNIST: a Novel Image Dataset for Benchmarking Machine Learning Algorithms"
authors: [Han Xiao, Kashif Rasul, Roland Vollgraf]
year: 2017
venue: "arXiv preprint"
arxiv: "1708.07747"
summary: Introduces Fashion-MNIST, 70,000 grayscale images of 28 by 28 pixels of fashion products in ten classes with 7,000 images per class, in the file format and split structure of MNIST, and benchmarks classical classifiers on it.
review: draft
---

## What it shows

- Fashion-MNIST is a dataset of $28\times 28$ grayscale images of $70{,}000$ fashion products from $10$ categories, with $7{,}000$ images per category: $60{,}000$ for training and $10{,}000$ for testing (Abstract, Section 2). It is built from the front-look thumbnails of $70{,}000$ unique products of Zalando's website, converted through a pipeline that trims edges, resizes the longest edge to $28$ pixels, sharpens, centers on a $28\times 28$ canvas, negates intensities and converts to 8-bit grayscale (Section 2, Figure 1).
- The class labels are the silhouette codes of the products, labeled by in-house fashion experts and reviewed by a separate team; the ten classes are T-Shirt/Top, Trouser, Pullover, Dress, Coat, Sandals, Shirt, Sneaker, Bag and Ankle boots (Section 2, Table 2). The training set receives a randomly-selected $6{,}000$ examples from each class, and images and labels are stored in the same file format as MNIST (Section 2, Table 1).
- As a benchmark, the paper reports test accuracies of classical classifiers — decision trees, k-nearest neighbours, and support vector machines with linear, RBF and sigmoid kernels — averaged over $5$ repetitions, side by side with the same classifiers on MNIST: of the $126$ configurations of Table 3, all but one score lower on Fashion-MNIST than on MNIST (the exception is the ExtraTreeClassifier with the gini criterion, depth $10$ and the random splitter: $0.739$ on Fashion against $0.737$ on MNIST) (Section 3, Table 3).

## Limits

- The dataset was collected from one company's website; products shot on a white background are excluded because of low contrast with the background (Section 2).
- The benchmark compares classical classifiers — decision trees, k-nearest neighbours, a naive Bayes, gradient boosting, a random forest, a passive-aggressive linear classifier, support vector machines and stochastic gradient descent — together with the MLPClassifier of Table 3, a neural network with one or two hidden layers, and the accuracies are those of the paper's own runs (Section 3).
