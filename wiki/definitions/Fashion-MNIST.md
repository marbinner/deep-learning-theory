---
type: definition
kind: object
family: dataset
summary: A dataset of 70,000 grayscale images of 28 by 28 pixels of fashion products in ten classes, with 60,000 training images, in the format and split structure of MNIST.
axis: [data, target]
source: "[[xiao2017fashion]]"
locator: "Abstract and Section 2"
modality: [image]
task: "Classification of the image of a fashion product into one of ten classes"
examples: 70000
classes: 10
input-size: "28 × 28 grayscale"
synthetic: no
review: draft
---

**Fashion-MNIST** is a dataset of $70{,}000$ grayscale images of $28 \times 28$ pixels, each showing one fashion product of one of ten classes, with $7{,}000$ images per class: $60{,}000$ for training, $6{,}000$ randomly selected from each class, and $10{,}000$ for testing. The images are converted from the product thumbnails of an online fashion store and stored in the same file format and with the same split structure as [[MNIST]], so that a classifier that reads MNIST reads Fashion-MNIST unchanged.

```quote
We present Fashion-MNIST, a new dataset comprising of $28\times 28$ grayscale images of $70,000$ fashion products from $10$ categories, with $7,000$ images per category. The training set has $60,000$ images and the test set has $10,000$ images. Fashion-MNIST is intended to serve as a direct drop-in replacement for the original MNIST dataset for benchmarking machine learning algorithms, as it shares the same image size, data format and the structure of training and testing splits.
```

## Remarks

- The images come from the front-look thumbnails of $70{,}000$ unique products of the Zalando website, converted by trimming edges close to the background colour, resizing the longest edge to $28$ pixels by subsampling, sharpening with a Gaussian operator, centering on a $28 \times 28$ canvas, negating intensities and converting to 8-bit grayscale (Section 2 of the source, Figure 1). Products photographed on a white background are left out because they contrast little with the background.
- The ten classes are T-Shirt/Top, Trouser, Pullover, Dress, Coat, Sandals, Shirt, Sneaker, Bag and Ankle boots; the labels are the silhouette codes of the products, labeled by in-house fashion experts and reviewed by a separate team (Section 2, Table 2).
- The task of classifying its images into its classes is [[Fashion-MNIST classification]]. The source states that Fashion-MNIST poses a more challenging classification task than MNIST, on which the paper's classical classifiers reach lower test accuracies (Section 3, Table 3).
