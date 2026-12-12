---
type: definition
kind: object
family: dataset
aliases: [Flickr-Faces-HQ]
summary: "Flickr-Faces-HQ, a dataset of 70,000 high-quality images of human faces at 1024 by 1024 pixels, crawled from Flickr and used to train a style-based GAN."
axis: data
source: "[[karras2019style]]"
locator: "Appendix A"
modality: image
examples: 70000
input-size: "1024 × 1024"
synthetic: no
review: draft
---

**FFHQ** (Flickr-Faces-HQ) is a dataset of 70,000 high-quality images of human faces at a resolution of $1024 \times 1024$ pixels. The images were crawled from Flickr, automatically aligned and cropped, and only images under permissive licences were kept; automatic filters pruned the set, and workers on Mechanical Turk removed the occasional statues, paintings and photographs of photographs. The dataset was introduced with a style-based generator for generative adversarial networks, which is trained and evaluated on it ([[karras2019style]], Appendix A and Section 2.1).

```quote
We have collected a new dataset of human faces, Flickr-Faces-HQ (FFHQ), consisting of 70,000 high-quality images at $1024^{2}$ resolution (Figure 7). The dataset includes vastly more variation than CelebA-HQ [30] in terms of age, ethnicity and image background, and also has much better coverage of accessories such as eyeglasses, sunglasses, hats, etc. The images were crawled from Flickr (thus inheriting all the biases of that website) and automatically aligned [31] and cropped. Only images under permissive licenses were collected. Various automatic filters were used to prune the set, and finally Mechanical Turk allowed us to remove the occasional statues, paintings, or photos of photos. We have made the dataset publicly available at https://github.com/NVlabs/ffhq-dataset
```

## Remarks

- The source assigns no class label to an image and describes no task for the dataset beyond training its generator on the images.
- The source reports that the images were automatically aligned, citing its reference 31, and cropped, and that the set was released publicly at `https://github.com/NVlabs/ffhq-dataset`.
