---
type: assumption
summary: Reconstruction uses only one degraded image and the architecture of the generator, with no training dataset of images.
axis: data
source: "[[ulyanov2020deep]]"
locator: "Section 1"
review: draft
---

The reconstruction is performed on a **single degraded image**: there is no training set of images, and the only data available besides the architecture of the generator is the one observed image $x_0$.

```quote
Instead of following the standard paradigm of training a ConvNet on a large dataset of example images, we fit a generator network to a single degraded image. In this scheme, the network weights serve as a parametrization of the restored image. The weights are randomly initialized and fitted to a specific degraded image under a task-dependent observation model.
[...]
In this manner, the only information used to perform reconstruction is contained in the single degraded input image and the handcrafted structure of the network used for reconstruction.
```

## Remarks

- This is the data condition of the experiments, not a condition on a distribution of images: the statement of a result names the particular image or benchmark used.
- The source also says that the network itself is not trained on any dataset beforehand, so no prior is learned from examples (Section 1).
