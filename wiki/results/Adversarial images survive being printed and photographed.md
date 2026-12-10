---
type: result
summary: Printed adversarial images photographed with a phone camera still fool Inception v3 on ImageNet, and no artificial transformation studied destroys all of them.
rigor: empirical
provenance: published
source: "[[kurakin2017adversarial]]"
locator: "Sections 3.3 and 4"
assumes: ["[[ImageNet]]", "[[Inputs in the unit box]]"]
unreported: [initialization, objective, algorithm, regime]
architectures: ["[[Convolutional networks]]"]
about: ["[[Adversarial examples]]"]
review: draft
---

Adversarial examples survive the physical world. Clean and adversarial images are printed on paper, photographed with a phone camera under uncontrolled indoor lighting, cropped automatically, and fed to a pretrained Inception v3 classifier; the average case uses 102 randomly chosen ImageNet validation images per experiment, and the prefiltered case 102 more selected for confident success before the photo. For fast-method perturbations of radius $16$ on the $0$–$255$ pixel scale, the photographed adversarial images are still misclassified at a top-1 rate of $63.6\%$ in the average case — the classifier's top-1 accuracy on them is $36.4\%$ — where the clean photos are classified at $79.8\%$ top-1 and $91.9\%$ top-5 accuracy (Table 1 of the source); the destruction rate — the fraction of adversarial images the transformation stops fooling the classifier — is not complete for any of the transformations studied (Section 4 of the source). On artificial transformations of the same images, brightness and contrast destroy fewer than $5\%$ of fast and basic iterative adversarial examples, and blur, noise and JPEG encoding destroy at most $80\%$–$90\%$ of the iterative ones: none of the transformations destroys all of them.

```quote
We showed that in such a set-up, a significant fraction of adversarial images crafted using the original network are misclassified even when fed to the classifier through the camera. This finding demonstrates the possibility of adversarial examples for machine learning systems in the physical world.
```

## Method

The attack is one of the methods of [[Fast gradient sign method]] and [[Projected gradient descent adversary]]: the fast method with one step, the basic iterative method with steps of one on the $0$–$255$ scale clipped back into the $\ell_\infty$ ball, and the iterative least-likely class method targeting the class the network considers least likely. The classifier is Inception v3 pretrained on ImageNet. The photos are taken with a Nexus 5x in normal indoor lighting, roughly square to the page; cropping uses QR codes in the corners of the printout, and photos in which any corner is not detected are discarded (about $3\%$–$6\%$ of images). The average case selects 102 images at random per experiment; the prefiltered case keeps only the images that were classified correctly before the transformation and confidently incorrectly after it.

## Remarks

- The result is one classifier and one physical setup: paper printouts photographed with one phone. The source expects attacks with other physical objects and other kinds of machine learning systems as future work, and says that none of its methods guarantees that a generated image will be misclassified.
- The destruction rate measures what the transformation does to the perturbation, not what an attacker could do: the transformations are applied after the adversarial example is built, without modeling them.
- The paper also demonstrates a black-box attack: printed adversarial images fool the TensorFlow camera demo, a different model from the one that generated them (Section 3.4).
