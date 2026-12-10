---
type: paper
title: "Adversarial examples in the physical world"
authors: [Alexey Kurakin, Ian J. Goodfellow, Samy Bengio]
year: 2018
venue: "Artificial Intelligence Safety and Security (Chapman and Hall/CRC, 2018)"
arxiv: "1607.02533"
doi: 10.1201/9781351251389-8
summary: Shows that adversarial images printed on paper and photographed still fool an image classifier, and introduces the iterative methods of generating them that stay within a bounded perturbation of every pixel.
review: draft
---

## What it shows

- Introduces the basic iterative method and the iterative least-likely class method: small steps of the fast gradient sign method, clipped back into the ball of maximum-norm radius epsilon around the original image after every step.
- Reports on the 50,000 ImageNet validation images that the fast method decreases the top-1 accuracy of Inception v3 by a factor of two even at the smallest perturbations, and that the iterative methods exploit finer perturbations and confuse the classifier at a higher rate.
- Prints clean and adversarial images, photographs them with a phone camera, and reports that a significant fraction of the photographed adversarial images are still misclassified: at a perturbation radius of 16 on a 0–255 pixel scale, the top-1 accuracy on the photographed adversarial images is 36.4% in the average case and 0.0% in the prefiltered case, against 79.8% on the clean photos in the average case.
- Reports that none of the artificial transformations studied — brightness, contrast, blur, noise, JPEG — destroys all of the adversarial examples, with destruction rates of iterative methods reaching 80%–90%.
- Demonstrates a black-box physical attack: printed adversarial images fool the TensorFlow camera demo, a different model from the one that generated them.

## Limits

The attacks are demonstrated on one classifier, Inception v3, and on one physical setup: images printed on paper and photographed. The destruction rate is measured after transformations that the attacker does not model. The paper says none of its methods guarantees that a generated image will be misclassified.
