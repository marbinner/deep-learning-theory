---
type: definition
kind: object
family: trained-model
summary: "Google DeepMind's open-vocabulary object detector of 2023, an efficiency-optimized OWL-ViT with a CLIP backbone, on Hugging Face as google/owlv2-base-patch16-ensemble."
axis: architecture
source: "[[minderer2023scaling]]"
locator: "Section 3.2 for the model and its efficiency improvements, Section A.6 for the optimizer and the schedule; the model card and the configuration of the released weights (`config`) for the release and the architecture numbers"
# Release
developer: Google DeepMind
released: "2023-06"
open-weights: yes
license: apache-2.0
modalities: [image, text]
config: https://huggingface.co/google/owlv2-base-patch16-ensemble/raw/main/config.json
# Size
parameters: 154966791
active-parameters:
layers: 12
width: 768
ffn-width: 3072
head-dimension: 64
attention-heads: 12
key-value-heads: 12
vocabulary: 49408
context-length: 16
tied-embeddings: no
# Attention
token-mixer: "[[Multi-head attention]]"
layer-pattern:
positional-encoding: "[[Learned absolute position embeddings]]"
qk-norm:
# Feed-forward
activation:
experts:
active-experts:
shared-experts:
routing:
dense-layers:
# Residual stream
normalization: "[[Layer normalization (definition)]]"
norm-placement: pre
connection: "[[Residual connection]]"
# Pretraining
training-tokens:
optimizer: "[[Adafactor]]"
schedule: "[[Inverse square root schedule]]"
batch-size: "256 mosaics for self-training (grids of up to 6×6 raw images in equal proportions, averaging 13.2 raw images, Table A2 row 11) and 256 for fine-tuning (mosaics up to 3×3, Table A2 row 14)"
precision:
multi-token-prediction:
data: "Self-trained on pseudo-box annotations on WebLI image-text pairs (about 10 billion images, filtered to about 2 billion for self-training), queried with word N-grams of the image-associated text; the CLIP backbone was initialized from a publicly available CLIP B/16 checkpoint trained on publicly available image-caption data, and the detection heads were randomly initialized and fine-tuned with the backbone on LVISbase (Table A2, row 14; Section 4.1); the model card's Data section describes the same fine-tuning on COCO and OpenImages but is marked 'to be updated for v2'."
# Post-training
post-training:
reasoning-mode:
distilled-from:
review: draft
---

**OWLv2** is Google DeepMind's open-vocabulary object detector of 2023, the `google/owlv2-base-patch16-ensemble` checkpoint of the detector that [[minderer2023scaling]] introduces as an efficiency-optimized variant of the OWL-ViT architecture: "an optimized architecture with improved training efficiency" that cuts training FLOPs by approximately 50% and doubles training throughput, and that "at inference ... is identical to the original OWL-ViT" (Section 3.2). It is a text-conditioned detector: a CLIP backbone whose image and text encoders are initialized from a contrastively trained image-text model, with the classification weights replaced by the text embeddings of free-text queries, and a lightweight classification and box head on each image token (model card). The released weights pair a 12-layer vision transformer of width 768 that reads a 960 by 960 pixel image as 16-pixel patches, with [[Multi-head attention]] over 12 heads of dimension 64 and feed-forward blocks of width 3,072 with the quick-GELU activation, and a 12-layer causal text transformer of width 512 with 8 heads, a vocabulary of 49,408 byte-pair tokens and a context of 16 tokens; both towers carry [[Layer normalization (definition)|layer normalization]] before each sub-layer over [[Residual connection|residual connections]] and [[Learned absolute position embeddings]], and each image token gets a box, a class score and an objectness score, so that one image yields one bounding box per patch. The improvements of OWLv2 over OWL-ViT are training-time only: 50% of the image patches are dropped during training by pixel variance, boxes and losses are computed only for the top $k$ tokens by an objectness head (about 10% of instances), raw images are combined into mosaics of up to 6×6, and training uses a variant of the [[Adafactor]] optimizer with an open-ended [[Inverse square root schedule]] of time-scale 10,000 steps (Sections 3.2, A.6). The released weights hold 154,966,791 parameters in all, and the paper's OWL-ST recipe self-trains OWLv2-class detectors on pseudo-boxes that an earlier detector predicted on WebLI image-text pairs, the CLIP B/16 model reaching 29.6% LVIS mAP$_{\text{rare}}$ after self-training and 36.2% after a brief fine-tuning on LVISbase (Table 1, rows 11 and 14).

```quote
We refer to the improved model as OWLv2. Note that at inference, the model is identical to the original OWL-ViT.
```

## Remarks

- The entry describes the weights that the repository `google/owlv2-base-patch16-ensemble` releases. The model card names the paper that proposed the model, [[minderer2023scaling]], gives the model date as June 2023, and says the weights are under the apache-2.0 licence; the repository record lists the same licence and the same arXiv identifier. The `released` property is the month of the model date the card gives; the repository was created on 13 October 2023, later than the model itself, as the commit history of the repository shows.
- The architecture numbers are those of the configuration file of the released weights, which states only the top level and the two tower types: `image_size` 960, `patch_size` 16, `projection_dim` 512, `logit_scale_init_value` 2.6592, `torch_dtype` float32. The numbers of each tower are the defaults of the `transformers` implementation the configuration names (`transformers_version` 4.35.0.dev0): the vision tower `hidden_size` 768, `intermediate_size` 3072, `num_hidden_layers` 12, `num_attention_heads` 12; the text tower `hidden_size` 512, `intermediate_size` 2048, `num_hidden_layers` 12, `num_attention_heads` 8, `vocab_size` 49408, `max_position_embeddings` 16, `hidden_act` quick_gelu. The entry takes the vision tower for `layers`, `width`, `ffn-width`, `attention-heads` and `head-dimension`, the tower that gives the model its name and the one the detector reads the image with; the text tower's 12 layers of width 512 and 8 heads are named in the body. The paper names the backbone only as a size, "CLIP B/16" (Table 1, row 11) and "the publicly available CLIP [24] checkpoints (B/16 and L/14)" (Section 4.1), and gives no depth, width or feed-forward width for any model; the numbers are the configuration's, and they are the CLIP B/16 numbers of [[radford2021learning]] (Table 20, the ViT-B/16 row: vision transformer 12 layers, width 768, 12 heads, patch size 16).
- The parameter count 154,966,791 is the total of the released safetensors file that the repository record gives for the checkpoint. The model page rounds it to 0.2B; the entry gives the exact total.
- The `token-mixer` links [[Multi-head attention]]: both towers are transformers with multi-head self-attention, the text tower under a causal mask, as the model card says ("a causal language model to get the text features" and "a masked self-attention Transformer as a text encoder") and as the `transformers` implementation builds it. `key-value-heads` is 12 and `head-dimension` 64: the released weights give the query, key and value projections the same width in both towers, so every head is a key and value head, and the width over the heads gives 64 in the vision tower (768 over 12) and in the text tower (512 over 8) as well; the [[CLIP ViT-L-14]] entry leaves the two properties empty because no source states them, and this entry states the vision tower's 12 from the configuration's `num_attention_heads` and computes the dimension from the width and the heads, as its own computation. `qk-norm` is left empty: no source states a normalization of the queries and keys before their product, and the implementation applies none.
- The `positional-encoding` links [[Learned absolute position embeddings]]: the released weights hold a learned position embedding for each of the 3,601 positions of the vision tower (the 60 by 60 patches of a 960 by 960 image at patch size 16, plus the class token) and for each of the 16 positions of the text tower, and the `transformers` implementation adds them to the token embeddings. `context-length` is 16, the `max_position_embeddings` of the text tower.
- The `activation` is left empty: the configuration names `quick_gelu`, which the `transformers` implementation defines as the sigmoid approximation $x\,\operatorname{sigm}(1.702x)$ of the Gaussian error linear unit (`QuickGELUActivation`, `input * torch.sigmoid(1.702 * input)`), and the wiki has no entry of the activation family for that function; the [[GELU]] entry is the exact Gaussian error linear unit, which `quick_gelu` approximates, and the entry does not link a property to a note that defines a different function, as the [[CLIP ViT-L-14]] entry does for the same activation. The body names the activation as quick-GELU.
- The `normalization` links [[Layer normalization (definition)]] and `norm-placement` is pre: the `transformers` implementation normalizes the input of each sub-layer (layer normalization before the attention and before the feed-forward block) and adds each branch to the residual stream unnormalized, which is the pre-normalization placement; the text tower additionally carries a final layer normalization, as does the vision tower over the class token. The `connection` links [[Residual connection]]: each block's output is added to its input.
- The `optimizer` links [[Adafactor]]: the paper says the training uses "a variant [36] of the Adafactor optimizer [28] instead of Adam [10]" (Section A.6, where [36] is the Scaling Vision Transformers paper and [28] is the Adafactor paper), and lists "Optimizer: Adafactor variant as in [36]" among the hyperparameters for all models (Section A.7). The wiki's [[Adafactor]] entry is the definition of the Adafactor optimizer itself; the variant of the Scaling Vision Transformers paper is a hyperparameter choice of that optimizer (its factored second moment with the settings of that paper), and the entry names the optimizer the source names. `schedule` links [[Inverse square root schedule]]: the paper says the learning rate follows "the open-ended inverse square-root schedule [30, 36] with a fixed time-scale of 10'000 steps" (Section A.6) and lists "Learning rate schedule: Inverse square-root [30] with timescale 10'000 steps" (Section A.7); the linked entry is the schedule of that decay, and the time-scale of 10,000 steps is the value the paper gives. The `batch-size` gives the batch of 256 of Table A2 for the B/16 models (rows 11 and 14), self-training and fine-tuning, with its unit: a training example is a mosaic; for self-training the grids are up to 6×6 raw images in equal proportions, averaging 13.2 raw images (Section 3.2), and for fine-tuning the mosaics are up to 3×3 (Section 4.1). `training-tokens` is left empty: the paper measures the training data in images and mosaics and gives no token count. `precision` is left empty: the paper names no number format, and the configuration's `torch_dtype` of float32 is the storage format of the released weights, not a number format of training. `multi-token-prediction` is left empty: the model is a detector, trained to predict boxes and class scores, not to predict the next token.
- `tied-embeddings` is no: the detector has no output layer that shares the weights of the input embedding; the text tower's embeddings feed the query embeddings of the class head, and the class head projects the image tokens into the text embedding space, so there is no shared input–output weight matrix.
- `data` names the training data as far as it is disclosed: the self-training runs on WebLI pseudo-annotations (Section 3.1, about 10 billion images, filtered to about 2 billion for self-training in Section 4.5), the backbone is initialized from a publicly available CLIP B/16 checkpoint, and the self-trained backbone and heads were fine-tuned on LVISbase (Table A2, row 14; Section 4.1: "after self-training, models are fine-tuned on LVISbase"; COCO appears only as an additional fine-tuning target, Section 4.2: "We also fine-tuned on COCO"). The model card's Data section describes the same fine-tuning on COCO and OpenImages ("The prediction heads of OWL-ViT, along with the CLIP backbone, are fine-tuned on publicly available object detection datasets such as COCO and OpenImages") but is the card's own stale description of OWL-ViT, marked "(to be updated for v2)"; the entry attributes that sentence to the card and does not state it as a fact about the released OWLv2 weights, which the paper fine-tunes on LVISbase. The repository that releases the OWLv2 checkpoints (the Scenic `owl_vit` project) names a checkpoint of its own for the B/16 model: its configuration `owl_v2_clip_b16.py` lists the three B/16 checkpoints — the self-trained checkpoint marked "Table 1 row 11", the one fine-tuned on LVISbase marked "Table 1 row 14", and `owl2-b16-960-st-ngrams-curated-ft-lvisbase-ens-cold-weight-05` marked "Figure 5 weight ensemble", which it sets as the `canonical_checkpoint` — and the README lists "OWLv2 CLIP B/16 ST/FT ens" at LVIS AP 43.9 and LVIS APr 40.5 against it. The name of that checkpoint (`...-st-ngrams-curated-ft-lvisbase-ens-cold-weight-05`) is the writer's only evidence that the released ensemble is a self-training on curated+N-gram pseudo-annotations, fine-tuning on LVISbase and a weight-space ensemble of the two checkpoints at mixing weight 0.5, and it is the writer's reading, not a fact the paper states: the paper's Figure 5 caption describes "B/16 models self-trained on N-gram pseudo-annotations" and "Ensembles were created between the longest-self-trained checkpoint and the weights obtained after finetuning that checkpoint for 20k steps" (Section 4.6), and the paper gives no mixing weight of 0.5 for any ensemble. No source states that the Hugging Face file is byte-identical to the Scenic checkpoint; the entry describes the weights the Hugging Face repository releases.
- The `post-training` is left empty: the paper's post-training is the fine-tuning of the self-trained model on LVISbase (and the weight-space ensembling of Section 4.6), and supervised fine-tuning on data is not an entry of the families `rl-algorithm` or `loss` that the property takes, which is a fact about the catalogue and not a claim of the paper; the [[BEiT-L]] and [[PaliGemma]] entries leave the property empty for the same reason. `reasoning-mode` and `distilled-from` are left empty: the paper describes no reasoning mode and no distillation source. The model is dense: it has no mixture-of-experts layer, so `experts`, `active-experts`, `shared-experts`, `routing` and `dense-layers` are left empty. `active-parameters` is left empty: the paper gives no count of the parameters that act on one input, and the model is dense.
- The OWL-ViT architecture this model is built on has no entry of the catalogue, written or planned, and the entry names it in the body; the CLIP backbone is the entry [[CLIP ViT-L-14]]'s family, and the paper's largest G/14 model is initialized from a SigLIP checkpoint (Section 4.1), not from the CLIP B/16 this entry describes. The paper's own text calls the recipe OWL-ST and the architecture OWLv2; the model card describes the released checkpoint as the OWLv2 model with a CLIP backbone, a ViT-B/16 image encoder and a masked self-attention text encoder.

> [!notation]
> - $\operatorname{sigm}$ — the logistic sigmoid function, $\operatorname{sigm}(x) = 1/(1+\mathrm{e}^{-x})$.
