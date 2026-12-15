---
type: assumption
summary: Each CIFAR-10 training image is randomly flipped left or right and zero-padded by four pixels on each side before a random crop restores its original size.
axis: data
source: "[[wenzel2020how]]"
locator: "Appendix A.1"
review: draft
---

For the CIFAR-10 experiments of the source, each training image $x$ is augmented by a random left/right flip and by zero-padding four pixels on all four sides followed by a random crop back to the original image size; the label $y$ is kept unchanged.

```quote
For experiments on CIFAR-10 we use data augmentation as follows:

- •

random left/right flipping of the input image;

- •

border-padding by zero values, four pixels in horizontal and vertical direction, followed by a random cropping of the image to its original size.
```

## Remarks

- This is a concrete instance of the [[Augmentation distribution|data augmentation]] defined on an input distribution.
- Treating the randomly augmented image as the input of the likelihood gives the perturbed likelihood discussed by [[izmailov2021what]] and [[nabarro2022data]].
