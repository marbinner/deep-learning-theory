---
type: definition
kind: object
family: trained-model
summary: "Microsoft Research's 50-layer residual network for ImageNet classification of 2015, on Hugging Face as microsoft/resnet-50."
axis: architecture
source: "[[he2016deep]]"
locator: "Section 3.3, Table 1; Section 3.4"
# Release
developer: Microsoft Research
released: "2015-12-10"
open-weights: yes
license: apache-2.0
modalities: [image]
config: https://huggingface.co/microsoft/resnet-50/raw/main/config.json
# Size
parameters:
active-parameters:
layers: 50
width:
ffn-width:
head-dimension:
attention-heads:
key-value-heads:
vocabulary:
context-length:
tied-embeddings:
# Attention
token-mixer:
layer-pattern:
positional-encoding:
qk-norm:
# Feed-forward
activation: "[[ReLU]]"
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[Batch normalization]]"
norm-placement:
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer:
schedule: "[[Reduce on plateau]]"
batch-size: "256 images"
precision:
multi-token-prediction:
data: "The ImageNet 2012 classification dataset: 1.28 million training images in 1000 classes, evaluated on 50,000 validation images ([[he2016deep]], Section 4.1; [[ImageNet]])"
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**ResNet-50** is a 50-layer residual network of [[he2016deep|He et al. 2015]]: a convolutional image classifier that a 7×7 convolution of stride 2 and a 3×3 max pool of stride 2 reduce to a 56×56 map, four stages of residual blocks halve the map and double its channels in turn — three, four, six and three blocks whose filters run 64, 128, 256 and 512 with a 2048-channel bottleneck — and a global average pooling with a 1000-way fully connected layer and softmax read the last map ([[he2016deep]], Section 3.3, Table 1). Each block of the last three stages is a bottleneck of three convolutions, 1×1, 3×3 and 1×1, joined to its input by a [[Residual connection]]; where the stage downsamples, the shortcut projects the input with a 1×1 convolution of stride 2, the paper's option B. Every convolution is followed by [[Batch normalization]] and the [[ReLU]] activation. The paper trains it on the 1.28 million training images of [[ImageNet]] with SGD with momentum on a minibatch of 256, the learning rate divided by 10 when the error plateaus — [[Reduce on plateau]] — and reports 22.85% top-1 and 6.71% top-5 error on the validation set under 10-crop testing (Table 3). The released weights on Hugging Face as `microsoft/resnet-50` are under the apache-2.0 licence, take an image as input and classify it into the 1000 ImageNet classes; its model card says they are the v1.5 variant, which moves the stride-2 convolution of a downsampling bottleneck from the 1×1 to the 3×3 convolution against the paper's design.

```quote
50-layer ResNet: We replace each 2-layer block in the 34-layer net with this 3-layer bottleneck block, resulting in a 50-layer ResNet (Table 1). We use option B for increasing dimensions. This model has 3.8 billion FLOPs. [...] We adopt batch normalization (BN) [16] right after each convolution and before activation, following [16]. We initialize the weights as in [13] and train all plain/residual nets from scratch. We use SGD with a mini-batch size of 256. The learning rate starts from 0.1 and is divided by 10 when the error plateaus, and the models are trained for up to $60\times 10^{4}$ iterations. We use a weight decay of 0.0001 and a momentum of 0.9.
```

## Remarks

- The architecture is the paper's Table 1, 50-layer column: conv1 is a 7×7 convolution with 64 filters and stride 2, the output 112×112; conv2_x to conv5_x hold three, four, six and three bottleneck blocks of 1×1, 3×3 and 1×1 convolutions with 64, 128, 256 and 512 filters in the middle and 256, 512, 1024 and 2048 at the ends, on maps of 56×56, 28×28, 14×14 and 7×7; the network ends with a global average pooling, a 1000-way fully connected layer and softmax, and the whole model has 3.8×10^9 multiply-adds (Table 1; Section 3.3). The block is the bottleneck of Figure 5, right; "50" counts the weighted layers. The published configuration file `microsoft/resnet-50/raw/main/config.json` gives the same architecture in the numbers of the `transformers` implementation: depths [3, 4, 6, 3] (sixteen blocks, forty-eight convolutions plus conv1 and the last layer), hidden_sizes [256, 512, 1024, 2048], embedding_size 64, layer_type bottleneck, hidden_act relu, num_channels 3, and one thousand label entries; `downsample_in_first_stage` false, so conv2_x does not downsample, as in the paper.
- The released weights are the v1.5 variant, not the paper's v1: the model card of `microsoft/resnet-50` says that in the bottleneck blocks which require downsampling, v1 has stride 2 in the first 1×1 convolution, whereas v1.5 has stride 2 in the 3×3 convolution, and that the change makes v1.5 about 0.5% more accurate in top-1 and about 5% slower in images per second, as the card's NVIDIA reference reports. The card also states that the team releasing ResNet wrote no model card and that the Hugging Face team wrote this one; the licence of the weights is apache-2.0, named in the card's front matter. The card states no parameter count; `parameters` is left empty, and no number is entered that no source states.
- `norm-placement`, `precision` and the token-mixer properties are left empty. The paper places batch normalization after each convolution and before the activation, which is neither the pre- nor the post-block placement of a residual stream, and the configuration's torch_dtype of float32 is the storage format of the released weights, not a number format of training. ResNet-50 has no attention layer and no feed-forward block of a transformer; its token mixer is the convolution, for which the catalogue holds no entry.
- The weights were released in the paper of 2015-12-10, whose report the authors published with them; the repository record on Hugging Face was created later, 2022-03-16, and says nothing about the release of the model itself. The developer is Microsoft Research, the affiliation the paper gives its authors.
- The schedule is Reduce on plateau: the rate starts at 0.1, is divided by 10 when the error plateaus, and training runs up to 60×10^4 iterations, with weight decay 0.0001 and momentum 0.9 (Section 3.4). The paper states no number format of training. The data is the ImageNet 2012 classification dataset: 1.28 million training images and 50,000 validation images in 1000 classes (Section 4.1). The paper's images are resized with the shorter side sampled in [256, 480], cropped 224×224, mean-subtracted and colour-augmented (Section 3.4); the model card of the released weights says they were pretrained at resolution 224×224.
- The post-training properties are left empty: nothing in the paper or the card fine-tunes, aligns or distils the released weights, and the model is dense — every parameter acts on every input — so the expert and routing properties are empty too.