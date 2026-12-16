---
type: assumption
summary: "The text models use single-layer LSTM encoders and decoders, and the image models use a ResNet encoder and a 13-layer gated PixelCNN decoder."
axis: architecture
source: "[[he2019lagging]]"
locator: "Section 6.1"
review: draft
---

The text models use a single-layer LSTM encoder and decoder, and the image models use a ResNet encoder and a 13-layer gated PixelCNN decoder, both with a 32-dimensional latent variable. The source follows the same configuration as Kim et al. (2018).

```quote
Following the same configuration as in Kim et al. (2018), we use a single layer LSTM as encoder and decoder for text. For images, we use a ResNet (He et al., 2016) encoder and a 13-layer Gated PixelCNN (van den Oord et al., 2016) decoder. We use 32-dimensional ${\mathbf{z}}$ and optimize ELBO objective with SGD for text and Adam (Kingma & Ba, 2015) for images.
```

## Remarks

The source varies the random seed over five restarts and reports means and standard deviations (Section 6.1). The optimizer details are stated in [[The inference network is optimized aggressively before each generator update]].
