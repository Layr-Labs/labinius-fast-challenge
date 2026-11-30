//! Native diagnostic A/B routes for stream-count (5 vs 6 vs 7), D=6/CP=208 tuning, and wide32.
//! Unused by `proof_generate` and stripped by LTO in production builds.
#![allow(dead_code)]

use super::*;

macro_rules! sms_wide16_5 {
 (plain) => { concat!(
"vmovdqa64 zmm20, zmmword ptr [{a} + 0]\n",
"vmovdqa64 zmm21, zmmword ptr [{a} + 64]\n",
"vmovdqa64 zmm22, zmmword ptr [{a} + 128]\n",
"vmovdqa64 zmm23, zmmword ptr [{a} + 192]\n",
"vmovdqa64 zmm24, zmmword ptr [{a} + 256]\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k} + 128]{{1to16}}\n",
"prefetchw [{a} + 320]\n",
"vmovdqa64 {x0}, zmmword ptr [{w} - 6912]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k} + 132]{{1to16}}\n",
"prefetchw [{a} + 384]\n",
"vmovdqa64 {x1}, zmmword ptr [{w} - 5184]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k} + 136]{{1to16}}\n",
"prefetchw [{a} + 448]\n",
"vmovdqa64 {x2}, zmmword ptr [{w} - 3456]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k} + 140]{{1to16}}\n",
"prefetchw [{a} + 512]\n",
"vmovdqa64 {x3}, zmmword ptr [{w} - 1728]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k} + 144]{{1to16}}\n",
"prefetchw [{a} + 576]\n",
"vmovdqa64 {x4}, zmmword ptr [{w}]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k} + 148]{{1to16}}\n",
"vmovdqa64 {x5}, zmmword ptr [{w} + 1728]\n",
"vpdpwssd zmm20, {x6}, dword ptr [{k} + 24]{{1to16}}\n",
"vpdpwssd zmm21, {x6}, dword ptr [{k} + 56]{{1to16}}\n",
"vpdpwssd zmm22, {x6}, dword ptr [{k} + 88]{{1to16}}\n",
"vpdpwssd zmm23, {x6}, dword ptr [{k} + 120]{{1to16}}\n",
"vpdpwssd zmm24, {x6}, dword ptr [{k} + 152]{{1to16}}\n",
"vmovdqa64 zmm30, zmmword ptr [{w} + 3456]\n",
"vpdpwssd zmm20, {x7}, dword ptr [{k} + 28]{{1to16}}\n",
"vpdpwssd zmm21, {x7}, dword ptr [{k} + 60]{{1to16}}\n",
"vpdpwssd zmm22, {x7}, dword ptr [{k} + 92]{{1to16}}\n",
"vpdpwssd zmm23, {x7}, dword ptr [{k} + 124]{{1to16}}\n",
"vpdpwssd zmm24, {x7}, dword ptr [{k} + 156]{{1to16}}\n",
"vmovdqa64 zmm29, zmmword ptr [{w} + 5184]\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k2} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k2} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k2} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k2} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k2} + 128]{{1to16}}\n",
"prefetcht0 [{k} + 960]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k2} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k2} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k2} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k2} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k2} + 132]{{1to16}}\n",
"prefetcht0 [{k2} + 960]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k2} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k2} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k2} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k2} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k2} + 136]{{1to16}}\n",
"prefetcht0 [{k} + 1024]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k2} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k2} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k2} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k2} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k2} + 140]{{1to16}}\n",
"prefetcht0 [{k2} + 1024]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k2} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k2} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k2} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k2} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k2} + 144]{{1to16}}\n",
"prefetcht0 [{k} + 1088]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k2} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k2} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k2} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k2} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k2} + 148]{{1to16}}\n",
"prefetcht0 [{k2} + 1088]\n",
"vpdpwssd zmm20, zmm30, dword ptr [{k2} + 24]{{1to16}}\n",
"vpdpwssd zmm21, zmm30, dword ptr [{k2} + 56]{{1to16}}\n",
"vpdpwssd zmm22, zmm30, dword ptr [{k2} + 88]{{1to16}}\n",
"vpdpwssd zmm23, zmm30, dword ptr [{k2} + 120]{{1to16}}\n",
"vpdpwssd zmm24, zmm30, dword ptr [{k2} + 152]{{1to16}}\n",
"vpdpwssd zmm20, zmm29, dword ptr [{k2} + 28]{{1to16}}\n",
"vpdpwssd zmm21, zmm29, dword ptr [{k2} + 60]{{1to16}}\n",
"vpdpwssd zmm22, zmm29, dword ptr [{k2} + 92]{{1to16}}\n",
"vpdpwssd zmm23, zmm29, dword ptr [{k2} + 124]{{1to16}}\n",
"vpdpwssd zmm24, zmm29, dword ptr [{k2} + 156]{{1to16}}\n",
"vmovdqa64 zmmword ptr [{a} + 0], zmm20\n",
"vmovdqa64 zmmword ptr [{a} + 64], zmm21\n",
"vmovdqa64 zmmword ptr [{a} + 128], zmm22\n",
"vmovdqa64 zmmword ptr [{a} + 192], zmm23\n",
"vmovdqa64 zmmword ptr [{a} + 256], zmm24\n",
) };
 (reduce) => { concat!(
"vmovdqa64 zmm20, zmmword ptr [{a} + 0]\n",
"vmovdqa64 zmm21, zmmword ptr [{a} + 64]\n",
"vmovdqa64 zmm22, zmmword ptr [{a} + 128]\n",
"vmovdqa64 zmm23, zmmword ptr [{a} + 192]\n",
"vmovdqa64 zmm24, zmmword ptr [{a} + 256]\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k} + 128]{{1to16}}\n",
"prefetchw [{a} + 320]\n",
"vmovdqa64 {x0}, zmmword ptr [{w} - 6912]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k} + 132]{{1to16}}\n",
"prefetchw [{a} + 384]\n",
"vmovdqa64 {x1}, zmmword ptr [{w} - 5184]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k} + 136]{{1to16}}\n",
"prefetchw [{a} + 448]\n",
"vmovdqa64 {x2}, zmmword ptr [{w} - 3456]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k} + 140]{{1to16}}\n",
"prefetchw [{a} + 512]\n",
"vmovdqa64 {x3}, zmmword ptr [{w} - 1728]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k} + 144]{{1to16}}\n",
"prefetchw [{a} + 576]\n",
"vmovdqa64 {x4}, zmmword ptr [{w}]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k} + 148]{{1to16}}\n",
"vmovdqa64 {x5}, zmmword ptr [{w} + 1728]\n",
"vpdpwssd zmm20, {x6}, dword ptr [{k} + 24]{{1to16}}\n",
"vpdpwssd zmm21, {x6}, dword ptr [{k} + 56]{{1to16}}\n",
"vpdpwssd zmm22, {x6}, dword ptr [{k} + 88]{{1to16}}\n",
"vpdpwssd zmm23, {x6}, dword ptr [{k} + 120]{{1to16}}\n",
"vpdpwssd zmm24, {x6}, dword ptr [{k} + 152]{{1to16}}\n",
"vmovdqa64 zmm30, zmmword ptr [{w} + 3456]\n",
"vpdpwssd zmm20, {x7}, dword ptr [{k} + 28]{{1to16}}\n",
"vpdpwssd zmm21, {x7}, dword ptr [{k} + 60]{{1to16}}\n",
"vpdpwssd zmm22, {x7}, dword ptr [{k} + 92]{{1to16}}\n",
"vpdpwssd zmm23, {x7}, dword ptr [{k} + 124]{{1to16}}\n",
"vpdpwssd zmm24, {x7}, dword ptr [{k} + 156]{{1to16}}\n",
"vmovdqa64 zmm29, zmmword ptr [{w} + 5184]\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k2} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k2} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k2} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k2} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k2} + 128]{{1to16}}\n",
"prefetcht0 [{k} + 960]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k2} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k2} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k2} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k2} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k2} + 132]{{1to16}}\n",
"prefetcht0 [{k2} + 960]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k2} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k2} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k2} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k2} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k2} + 136]{{1to16}}\n",
"prefetcht0 [{k} + 1024]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k2} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k2} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k2} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k2} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k2} + 140]{{1to16}}\n",
"prefetcht0 [{k2} + 1024]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k2} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k2} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k2} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k2} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k2} + 144]{{1to16}}\n",
"prefetcht0 [{k} + 1088]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k2} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k2} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k2} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k2} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k2} + 148]{{1to16}}\n",
"prefetcht0 [{k2} + 1088]\n",
"vpdpwssd zmm20, zmm30, dword ptr [{k2} + 24]{{1to16}}\n",
"vpdpwssd zmm21, zmm30, dword ptr [{k2} + 56]{{1to16}}\n",
"vpdpwssd zmm22, zmm30, dword ptr [{k2} + 88]{{1to16}}\n",
"vpdpwssd zmm23, zmm30, dword ptr [{k2} + 120]{{1to16}}\n",
"vpdpwssd zmm24, zmm30, dword ptr [{k2} + 152]{{1to16}}\n",
"vpdpwssd zmm20, zmm29, dword ptr [{k2} + 28]{{1to16}}\n",
"vpdpwssd zmm21, zmm29, dword ptr [{k2} + 60]{{1to16}}\n",
"vpdpwssd zmm22, zmm29, dword ptr [{k2} + 92]{{1to16}}\n",
"vpdpwssd zmm23, zmm29, dword ptr [{k2} + 124]{{1to16}}\n",
"vpdpwssd zmm24, zmm29, dword ptr [{k2} + 156]{{1to16}}\n",
"vpxord zmm29, zmm20, zmm28\n",
"vpxord zmm26, zmm21, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vpmaddwd zmm26, zmm26, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 0], zmm29\n",
"vmovdqa64 zmmword ptr [{a} + 64], zmm26\n",
"vpxord zmm29, zmm22, zmm28\n",
"vpxord zmm26, zmm23, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vpmaddwd zmm26, zmm26, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 128], zmm29\n",
"vmovdqa64 zmmword ptr [{a} + 192], zmm26\n",
"vpxord zmm29, zmm24, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 256], zmm29\n",
) };
 (reduce_first) => { concat!(
"vmovdqa64 zmm20, zmmword ptr [{a} + 0]\n",
"vpbroadcastd zmm21, dword ptr [{b} + 0]\n",
"vpbroadcastd zmm22, dword ptr [{b} + 4]\n",
"vpbroadcastd zmm23, dword ptr [{b} + 8]\n",
"vpbroadcastd zmm24, dword ptr [{b} + 12]\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k} + 128]{{1to16}}\n",
"prefetchw [{a} + 320]\n",
"vmovdqa64 {x0}, zmmword ptr [{w} - 6912]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k} + 132]{{1to16}}\n",
"prefetchw [{a} + 384]\n",
"vmovdqa64 {x1}, zmmword ptr [{w} - 5184]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k} + 136]{{1to16}}\n",
"prefetchw [{a} + 448]\n",
"vmovdqa64 {x2}, zmmword ptr [{w} - 3456]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k} + 140]{{1to16}}\n",
"prefetchw [{a} + 512]\n",
"vmovdqa64 {x3}, zmmword ptr [{w} - 1728]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k} + 144]{{1to16}}\n",
"prefetchw [{a} + 576]\n",
"vmovdqa64 {x4}, zmmword ptr [{w}]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k} + 148]{{1to16}}\n",
"vmovdqa64 {x5}, zmmword ptr [{w} + 1728]\n",
"vpdpwssd zmm20, {x6}, dword ptr [{k} + 24]{{1to16}}\n",
"vpdpwssd zmm21, {x6}, dword ptr [{k} + 56]{{1to16}}\n",
"vpdpwssd zmm22, {x6}, dword ptr [{k} + 88]{{1to16}}\n",
"vpdpwssd zmm23, {x6}, dword ptr [{k} + 120]{{1to16}}\n",
"vpdpwssd zmm24, {x6}, dword ptr [{k} + 152]{{1to16}}\n",
"vmovdqa64 zmm30, zmmword ptr [{w} + 3456]\n",
"vpdpwssd zmm20, {x7}, dword ptr [{k} + 28]{{1to16}}\n",
"vpdpwssd zmm21, {x7}, dword ptr [{k} + 60]{{1to16}}\n",
"vpdpwssd zmm22, {x7}, dword ptr [{k} + 92]{{1to16}}\n",
"vpdpwssd zmm23, {x7}, dword ptr [{k} + 124]{{1to16}}\n",
"vpdpwssd zmm24, {x7}, dword ptr [{k} + 156]{{1to16}}\n",
"vmovdqa64 zmm29, zmmword ptr [{w} + 5184]\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k2} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k2} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k2} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k2} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k2} + 128]{{1to16}}\n",
"prefetcht0 [{k} + 960]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k2} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k2} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k2} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k2} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k2} + 132]{{1to16}}\n",
"prefetcht0 [{k2} + 960]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k2} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k2} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k2} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k2} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k2} + 136]{{1to16}}\n",
"prefetcht0 [{k} + 1024]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k2} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k2} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k2} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k2} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k2} + 140]{{1to16}}\n",
"prefetcht0 [{k2} + 1024]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k2} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k2} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k2} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k2} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k2} + 144]{{1to16}}\n",
"prefetcht0 [{k} + 1088]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k2} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k2} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k2} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k2} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k2} + 148]{{1to16}}\n",
"prefetcht0 [{k2} + 1088]\n",
"vpdpwssd zmm20, zmm30, dword ptr [{k2} + 24]{{1to16}}\n",
"vpdpwssd zmm21, zmm30, dword ptr [{k2} + 56]{{1to16}}\n",
"vpdpwssd zmm22, zmm30, dword ptr [{k2} + 88]{{1to16}}\n",
"vpdpwssd zmm23, zmm30, dword ptr [{k2} + 120]{{1to16}}\n",
"vpdpwssd zmm24, zmm30, dword ptr [{k2} + 152]{{1to16}}\n",
"vpdpwssd zmm20, zmm29, dword ptr [{k2} + 28]{{1to16}}\n",
"vpdpwssd zmm21, zmm29, dword ptr [{k2} + 60]{{1to16}}\n",
"vpdpwssd zmm22, zmm29, dword ptr [{k2} + 92]{{1to16}}\n",
"vpdpwssd zmm23, zmm29, dword ptr [{k2} + 124]{{1to16}}\n",
"vpdpwssd zmm24, zmm29, dword ptr [{k2} + 156]{{1to16}}\n",
"vpxord zmm29, zmm20, zmm28\n",
"vpxord zmm26, zmm21, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vpmaddwd zmm26, zmm26, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 0], zmm29\n",
"vmovdqa64 zmmword ptr [{a} + 64], zmm26\n",
"vpxord zmm29, zmm22, zmm28\n",
"vpxord zmm26, zmm23, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vpmaddwd zmm26, zmm26, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 128], zmm29\n",
"vmovdqa64 zmmword ptr [{a} + 192], zmm26\n",
"vpxord zmm29, zmm24, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 256], zmm29\n",
) };
 (plain_first) => { concat!(
"vmovdqa64 zmm20, zmmword ptr [{a} + 0]\n",
"vpbroadcastd zmm21, dword ptr [{b} + 0]\n",
"vpbroadcastd zmm22, dword ptr [{b} + 4]\n",
"vpbroadcastd zmm23, dword ptr [{b} + 8]\n",
"vpbroadcastd zmm24, dword ptr [{b} + 12]\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k} + 128]{{1to16}}\n",
"prefetchw [{a} + 320]\n",
"vmovdqa64 {x0}, zmmword ptr [{w} - 6912]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k} + 132]{{1to16}}\n",
"prefetchw [{a} + 384]\n",
"vmovdqa64 {x1}, zmmword ptr [{w} - 5184]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k} + 136]{{1to16}}\n",
"prefetchw [{a} + 448]\n",
"vmovdqa64 {x2}, zmmword ptr [{w} - 3456]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k} + 140]{{1to16}}\n",
"prefetchw [{a} + 512]\n",
"vmovdqa64 {x3}, zmmword ptr [{w} - 1728]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k} + 144]{{1to16}}\n",
"prefetchw [{a} + 576]\n",
"vmovdqa64 {x4}, zmmword ptr [{w}]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k} + 148]{{1to16}}\n",
"vmovdqa64 {x5}, zmmword ptr [{w} + 1728]\n",
"vpdpwssd zmm20, {x6}, dword ptr [{k} + 24]{{1to16}}\n",
"vpdpwssd zmm21, {x6}, dword ptr [{k} + 56]{{1to16}}\n",
"vpdpwssd zmm22, {x6}, dword ptr [{k} + 88]{{1to16}}\n",
"vpdpwssd zmm23, {x6}, dword ptr [{k} + 120]{{1to16}}\n",
"vpdpwssd zmm24, {x6}, dword ptr [{k} + 152]{{1to16}}\n",
"vmovdqa64 zmm30, zmmword ptr [{w} + 3456]\n",
"vpdpwssd zmm20, {x7}, dword ptr [{k} + 28]{{1to16}}\n",
"vpdpwssd zmm21, {x7}, dword ptr [{k} + 60]{{1to16}}\n",
"vpdpwssd zmm22, {x7}, dword ptr [{k} + 92]{{1to16}}\n",
"vpdpwssd zmm23, {x7}, dword ptr [{k} + 124]{{1to16}}\n",
"vpdpwssd zmm24, {x7}, dword ptr [{k} + 156]{{1to16}}\n",
"vmovdqa64 zmm29, zmmword ptr [{w} + 5184]\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k2} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k2} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k2} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k2} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k2} + 128]{{1to16}}\n",
"prefetcht0 [{k} + 960]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k2} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k2} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k2} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k2} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k2} + 132]{{1to16}}\n",
"prefetcht0 [{k2} + 960]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k2} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k2} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k2} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k2} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k2} + 136]{{1to16}}\n",
"prefetcht0 [{k} + 1024]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k2} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k2} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k2} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k2} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k2} + 140]{{1to16}}\n",
"prefetcht0 [{k2} + 1024]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k2} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k2} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k2} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k2} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k2} + 144]{{1to16}}\n",
"prefetcht0 [{k} + 1088]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k2} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k2} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k2} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k2} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k2} + 148]{{1to16}}\n",
"prefetcht0 [{k2} + 1088]\n",
"vpdpwssd zmm20, zmm30, dword ptr [{k2} + 24]{{1to16}}\n",
"vpdpwssd zmm21, zmm30, dword ptr [{k2} + 56]{{1to16}}\n",
"vpdpwssd zmm22, zmm30, dword ptr [{k2} + 88]{{1to16}}\n",
"vpdpwssd zmm23, zmm30, dword ptr [{k2} + 120]{{1to16}}\n",
"vpdpwssd zmm24, zmm30, dword ptr [{k2} + 152]{{1to16}}\n",
"vpdpwssd zmm20, zmm29, dword ptr [{k2} + 28]{{1to16}}\n",
"vpdpwssd zmm21, zmm29, dword ptr [{k2} + 60]{{1to16}}\n",
"vpdpwssd zmm22, zmm29, dword ptr [{k2} + 92]{{1to16}}\n",
"vpdpwssd zmm23, zmm29, dword ptr [{k2} + 124]{{1to16}}\n",
"vpdpwssd zmm24, zmm29, dword ptr [{k2} + 156]{{1to16}}\n",
"vmovdqa64 zmmword ptr [{a} + 0], zmm20\n",
"vmovdqa64 zmmword ptr [{a} + 64], zmm21\n",
"vmovdqa64 zmmword ptr [{a} + 128], zmm22\n",
"vmovdqa64 zmmword ptr [{a} + 192], zmm23\n",
"vmovdqa64 zmmword ptr [{a} + 256], zmm24\n",
) };
}

macro_rules! sms_wide16_7 {
 (plain) => { concat!(
"vmovdqa64 zmm20, zmmword ptr [{a} + 0]\n",
"vmovdqa64 zmm21, zmmword ptr [{a} + 64]\n",
"vmovdqa64 zmm22, zmmword ptr [{a} + 128]\n",
"vmovdqa64 zmm23, zmmword ptr [{a} + 192]\n",
"vmovdqa64 zmm24, zmmword ptr [{a} + 256]\n",
"vmovdqa64 zmm25, zmmword ptr [{a} + 320]\n",
"vmovdqa64 zmm26, zmmword ptr [{a} + 384]\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k} + 128]{{1to16}}\n",
"vpdpwssd zmm25, {x0}, dword ptr [{k} + 160]{{1to16}}\n",
"vpdpwssd zmm26, {x0}, dword ptr [{k} + 192]{{1to16}}\n",
"prefetchw [{a} + 448]\n",
"vmovdqa64 {x0}, zmmword ptr [{w} - 6912]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k} + 132]{{1to16}}\n",
"vpdpwssd zmm25, {x1}, dword ptr [{k} + 164]{{1to16}}\n",
"vpdpwssd zmm26, {x1}, dword ptr [{k} + 196]{{1to16}}\n",
"prefetchw [{a} + 512]\n",
"vmovdqa64 {x1}, zmmword ptr [{w} - 5184]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k} + 136]{{1to16}}\n",
"vpdpwssd zmm25, {x2}, dword ptr [{k} + 168]{{1to16}}\n",
"vpdpwssd zmm26, {x2}, dword ptr [{k} + 200]{{1to16}}\n",
"prefetchw [{a} + 576]\n",
"vmovdqa64 {x2}, zmmword ptr [{w} - 3456]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k} + 140]{{1to16}}\n",
"vpdpwssd zmm25, {x3}, dword ptr [{k} + 172]{{1to16}}\n",
"vpdpwssd zmm26, {x3}, dword ptr [{k} + 204]{{1to16}}\n",
"prefetchw [{a} + 640]\n",
"vmovdqa64 {x3}, zmmword ptr [{w} - 1728]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k} + 144]{{1to16}}\n",
"vpdpwssd zmm25, {x4}, dword ptr [{k} + 176]{{1to16}}\n",
"vpdpwssd zmm26, {x4}, dword ptr [{k} + 208]{{1to16}}\n",
"prefetchw [{a} + 704]\n",
"vmovdqa64 {x4}, zmmword ptr [{w}]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k} + 148]{{1to16}}\n",
"vpdpwssd zmm25, {x5}, dword ptr [{k} + 180]{{1to16}}\n",
"vpdpwssd zmm26, {x5}, dword ptr [{k} + 212]{{1to16}}\n",
"prefetchw [{a} + 768]\n",
"vmovdqa64 {x5}, zmmword ptr [{w} + 1728]\n",
"vpdpwssd zmm20, {x6}, dword ptr [{k} + 24]{{1to16}}\n",
"vpdpwssd zmm21, {x6}, dword ptr [{k} + 56]{{1to16}}\n",
"vpdpwssd zmm22, {x6}, dword ptr [{k} + 88]{{1to16}}\n",
"vpdpwssd zmm23, {x6}, dword ptr [{k} + 120]{{1to16}}\n",
"vpdpwssd zmm24, {x6}, dword ptr [{k} + 152]{{1to16}}\n",
"vpdpwssd zmm25, {x6}, dword ptr [{k} + 184]{{1to16}}\n",
"vpdpwssd zmm26, {x6}, dword ptr [{k} + 216]{{1to16}}\n",
"prefetchw [{a} + 832]\n",
"vmovdqa64 zmm30, zmmword ptr [{w} + 3456]\n",
"vpdpwssd zmm20, {x7}, dword ptr [{k} + 28]{{1to16}}\n",
"vpdpwssd zmm21, {x7}, dword ptr [{k} + 60]{{1to16}}\n",
"vpdpwssd zmm22, {x7}, dword ptr [{k} + 92]{{1to16}}\n",
"vpdpwssd zmm23, {x7}, dword ptr [{k} + 124]{{1to16}}\n",
"vpdpwssd zmm24, {x7}, dword ptr [{k} + 156]{{1to16}}\n",
"vpdpwssd zmm25, {x7}, dword ptr [{k} + 188]{{1to16}}\n",
"vpdpwssd zmm26, {x7}, dword ptr [{k} + 220]{{1to16}}\n",
"vmovdqa64 zmm29, zmmword ptr [{w} + 5184]\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k2} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k2} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k2} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k2} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k2} + 128]{{1to16}}\n",
"vpdpwssd zmm25, {x0}, dword ptr [{k2} + 160]{{1to16}}\n",
"vpdpwssd zmm26, {x0}, dword ptr [{k2} + 192]{{1to16}}\n",
"prefetcht0 [{k} + 1120]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k2} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k2} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k2} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k2} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k2} + 132]{{1to16}}\n",
"vpdpwssd zmm25, {x1}, dword ptr [{k2} + 164]{{1to16}}\n",
"vpdpwssd zmm26, {x1}, dword ptr [{k2} + 196]{{1to16}}\n",
"prefetcht0 [{k2} + 1120]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k2} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k2} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k2} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k2} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k2} + 136]{{1to16}}\n",
"vpdpwssd zmm25, {x2}, dword ptr [{k2} + 168]{{1to16}}\n",
"vpdpwssd zmm26, {x2}, dword ptr [{k2} + 200]{{1to16}}\n",
"prefetcht0 [{k} + 1184]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k2} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k2} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k2} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k2} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k2} + 140]{{1to16}}\n",
"vpdpwssd zmm25, {x3}, dword ptr [{k2} + 172]{{1to16}}\n",
"vpdpwssd zmm26, {x3}, dword ptr [{k2} + 204]{{1to16}}\n",
"prefetcht0 [{k2} + 1184]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k2} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k2} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k2} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k2} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k2} + 144]{{1to16}}\n",
"vpdpwssd zmm25, {x4}, dword ptr [{k2} + 176]{{1to16}}\n",
"vpdpwssd zmm26, {x4}, dword ptr [{k2} + 208]{{1to16}}\n",
"prefetcht0 [{k} + 1248]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k2} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k2} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k2} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k2} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k2} + 148]{{1to16}}\n",
"vpdpwssd zmm25, {x5}, dword ptr [{k2} + 180]{{1to16}}\n",
"vpdpwssd zmm26, {x5}, dword ptr [{k2} + 212]{{1to16}}\n",
"prefetcht0 [{k2} + 1248]\n",
"vpdpwssd zmm20, zmm30, dword ptr [{k2} + 24]{{1to16}}\n",
"vpdpwssd zmm21, zmm30, dword ptr [{k2} + 56]{{1to16}}\n",
"vpdpwssd zmm22, zmm30, dword ptr [{k2} + 88]{{1to16}}\n",
"vpdpwssd zmm23, zmm30, dword ptr [{k2} + 120]{{1to16}}\n",
"vpdpwssd zmm24, zmm30, dword ptr [{k2} + 152]{{1to16}}\n",
"vpdpwssd zmm25, zmm30, dword ptr [{k2} + 184]{{1to16}}\n",
"vpdpwssd zmm26, zmm30, dword ptr [{k2} + 216]{{1to16}}\n",
"prefetcht0 [{k} + 1312]\n",
"vpdpwssd zmm20, zmm29, dword ptr [{k2} + 28]{{1to16}}\n",
"vpdpwssd zmm21, zmm29, dword ptr [{k2} + 60]{{1to16}}\n",
"vpdpwssd zmm22, zmm29, dword ptr [{k2} + 92]{{1to16}}\n",
"vpdpwssd zmm23, zmm29, dword ptr [{k2} + 124]{{1to16}}\n",
"vpdpwssd zmm24, zmm29, dword ptr [{k2} + 156]{{1to16}}\n",
"vpdpwssd zmm25, zmm29, dword ptr [{k2} + 188]{{1to16}}\n",
"vpdpwssd zmm26, zmm29, dword ptr [{k2} + 220]{{1to16}}\n",
"prefetcht0 [{k2} + 1312]\n",
"vmovdqa64 zmmword ptr [{a} + 0], zmm20\n",
"vmovdqa64 zmmword ptr [{a} + 64], zmm21\n",
"vmovdqa64 zmmword ptr [{a} + 128], zmm22\n",
"vmovdqa64 zmmword ptr [{a} + 192], zmm23\n",
"vmovdqa64 zmmword ptr [{a} + 256], zmm24\n",
"vmovdqa64 zmmword ptr [{a} + 320], zmm25\n",
"vmovdqa64 zmmword ptr [{a} + 384], zmm26\n",
) };
 (reduce) => { concat!(
"vmovdqa64 zmm20, zmmword ptr [{a} + 0]\n",
"vmovdqa64 zmm21, zmmword ptr [{a} + 64]\n",
"vmovdqa64 zmm22, zmmword ptr [{a} + 128]\n",
"vmovdqa64 zmm23, zmmword ptr [{a} + 192]\n",
"vmovdqa64 zmm24, zmmword ptr [{a} + 256]\n",
"vmovdqa64 zmm25, zmmword ptr [{a} + 320]\n",
"vmovdqa64 zmm26, zmmword ptr [{a} + 384]\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k} + 128]{{1to16}}\n",
"vpdpwssd zmm25, {x0}, dword ptr [{k} + 160]{{1to16}}\n",
"vpdpwssd zmm26, {x0}, dword ptr [{k} + 192]{{1to16}}\n",
"prefetchw [{a} + 448]\n",
"vmovdqa64 {x0}, zmmword ptr [{w} - 6912]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k} + 132]{{1to16}}\n",
"vpdpwssd zmm25, {x1}, dword ptr [{k} + 164]{{1to16}}\n",
"vpdpwssd zmm26, {x1}, dword ptr [{k} + 196]{{1to16}}\n",
"prefetchw [{a} + 512]\n",
"vmovdqa64 {x1}, zmmword ptr [{w} - 5184]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k} + 136]{{1to16}}\n",
"vpdpwssd zmm25, {x2}, dword ptr [{k} + 168]{{1to16}}\n",
"vpdpwssd zmm26, {x2}, dword ptr [{k} + 200]{{1to16}}\n",
"prefetchw [{a} + 576]\n",
"vmovdqa64 {x2}, zmmword ptr [{w} - 3456]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k} + 140]{{1to16}}\n",
"vpdpwssd zmm25, {x3}, dword ptr [{k} + 172]{{1to16}}\n",
"vpdpwssd zmm26, {x3}, dword ptr [{k} + 204]{{1to16}}\n",
"prefetchw [{a} + 640]\n",
"vmovdqa64 {x3}, zmmword ptr [{w} - 1728]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k} + 144]{{1to16}}\n",
"vpdpwssd zmm25, {x4}, dword ptr [{k} + 176]{{1to16}}\n",
"vpdpwssd zmm26, {x4}, dword ptr [{k} + 208]{{1to16}}\n",
"prefetchw [{a} + 704]\n",
"vmovdqa64 {x4}, zmmword ptr [{w}]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k} + 148]{{1to16}}\n",
"vpdpwssd zmm25, {x5}, dword ptr [{k} + 180]{{1to16}}\n",
"vpdpwssd zmm26, {x5}, dword ptr [{k} + 212]{{1to16}}\n",
"prefetchw [{a} + 768]\n",
"vmovdqa64 {x5}, zmmword ptr [{w} + 1728]\n",
"vpdpwssd zmm20, {x6}, dword ptr [{k} + 24]{{1to16}}\n",
"vpdpwssd zmm21, {x6}, dword ptr [{k} + 56]{{1to16}}\n",
"vpdpwssd zmm22, {x6}, dword ptr [{k} + 88]{{1to16}}\n",
"vpdpwssd zmm23, {x6}, dword ptr [{k} + 120]{{1to16}}\n",
"vpdpwssd zmm24, {x6}, dword ptr [{k} + 152]{{1to16}}\n",
"vpdpwssd zmm25, {x6}, dword ptr [{k} + 184]{{1to16}}\n",
"vpdpwssd zmm26, {x6}, dword ptr [{k} + 216]{{1to16}}\n",
"prefetchw [{a} + 832]\n",
"vmovdqa64 zmm30, zmmword ptr [{w} + 3456]\n",
"vpdpwssd zmm20, {x7}, dword ptr [{k} + 28]{{1to16}}\n",
"vpdpwssd zmm21, {x7}, dword ptr [{k} + 60]{{1to16}}\n",
"vpdpwssd zmm22, {x7}, dword ptr [{k} + 92]{{1to16}}\n",
"vpdpwssd zmm23, {x7}, dword ptr [{k} + 124]{{1to16}}\n",
"vpdpwssd zmm24, {x7}, dword ptr [{k} + 156]{{1to16}}\n",
"vpdpwssd zmm25, {x7}, dword ptr [{k} + 188]{{1to16}}\n",
"vpdpwssd zmm26, {x7}, dword ptr [{k} + 220]{{1to16}}\n",
"vmovdqa64 zmm29, zmmword ptr [{w} + 5184]\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k2} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k2} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k2} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k2} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k2} + 128]{{1to16}}\n",
"vpdpwssd zmm25, {x0}, dword ptr [{k2} + 160]{{1to16}}\n",
"vpdpwssd zmm26, {x0}, dword ptr [{k2} + 192]{{1to16}}\n",
"prefetcht0 [{k} + 1120]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k2} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k2} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k2} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k2} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k2} + 132]{{1to16}}\n",
"vpdpwssd zmm25, {x1}, dword ptr [{k2} + 164]{{1to16}}\n",
"vpdpwssd zmm26, {x1}, dword ptr [{k2} + 196]{{1to16}}\n",
"prefetcht0 [{k2} + 1120]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k2} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k2} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k2} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k2} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k2} + 136]{{1to16}}\n",
"vpdpwssd zmm25, {x2}, dword ptr [{k2} + 168]{{1to16}}\n",
"vpdpwssd zmm26, {x2}, dword ptr [{k2} + 200]{{1to16}}\n",
"prefetcht0 [{k} + 1184]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k2} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k2} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k2} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k2} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k2} + 140]{{1to16}}\n",
"vpdpwssd zmm25, {x3}, dword ptr [{k2} + 172]{{1to16}}\n",
"vpdpwssd zmm26, {x3}, dword ptr [{k2} + 204]{{1to16}}\n",
"prefetcht0 [{k2} + 1184]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k2} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k2} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k2} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k2} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k2} + 144]{{1to16}}\n",
"vpdpwssd zmm25, {x4}, dword ptr [{k2} + 176]{{1to16}}\n",
"vpdpwssd zmm26, {x4}, dword ptr [{k2} + 208]{{1to16}}\n",
"prefetcht0 [{k} + 1248]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k2} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k2} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k2} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k2} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k2} + 148]{{1to16}}\n",
"vpdpwssd zmm25, {x5}, dword ptr [{k2} + 180]{{1to16}}\n",
"vpdpwssd zmm26, {x5}, dword ptr [{k2} + 212]{{1to16}}\n",
"prefetcht0 [{k2} + 1248]\n",
"vpdpwssd zmm20, zmm30, dword ptr [{k2} + 24]{{1to16}}\n",
"vpdpwssd zmm21, zmm30, dword ptr [{k2} + 56]{{1to16}}\n",
"vpdpwssd zmm22, zmm30, dword ptr [{k2} + 88]{{1to16}}\n",
"vpdpwssd zmm23, zmm30, dword ptr [{k2} + 120]{{1to16}}\n",
"vpdpwssd zmm24, zmm30, dword ptr [{k2} + 152]{{1to16}}\n",
"vpdpwssd zmm25, zmm30, dword ptr [{k2} + 184]{{1to16}}\n",
"vpdpwssd zmm26, zmm30, dword ptr [{k2} + 216]{{1to16}}\n",
"prefetcht0 [{k} + 1312]\n",
"vpdpwssd zmm20, zmm29, dword ptr [{k2} + 28]{{1to16}}\n",
"vpdpwssd zmm21, zmm29, dword ptr [{k2} + 60]{{1to16}}\n",
"vpdpwssd zmm22, zmm29, dword ptr [{k2} + 92]{{1to16}}\n",
"vpdpwssd zmm23, zmm29, dword ptr [{k2} + 124]{{1to16}}\n",
"vpdpwssd zmm24, zmm29, dword ptr [{k2} + 156]{{1to16}}\n",
"vpdpwssd zmm25, zmm29, dword ptr [{k2} + 188]{{1to16}}\n",
"vpdpwssd zmm26, zmm29, dword ptr [{k2} + 220]{{1to16}}\n",
"prefetcht0 [{k2} + 1312]\n",
"vpxord zmm29, zmm20, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 0], zmm29\n",
"vpxord zmm29, zmm21, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 64], zmm29\n",
"vpxord zmm29, zmm22, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 128], zmm29\n",
"vpxord zmm29, zmm23, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 192], zmm29\n",
"vpxord zmm29, zmm24, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 256], zmm29\n",
"vpxord zmm29, zmm25, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 320], zmm29\n",
"vpxord zmm29, zmm26, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 384], zmm29\n",
) };
 (reduce_first) => { concat!(
"vmovdqa64 zmm20, zmmword ptr [{a} + 0]\n",
"vpbroadcastd zmm21, dword ptr [{b} + 0]\n",
"vpbroadcastd zmm22, dword ptr [{b} + 4]\n",
"vpbroadcastd zmm23, dword ptr [{b} + 8]\n",
"vpbroadcastd zmm24, dword ptr [{b} + 12]\n",
"vpbroadcastd zmm25, dword ptr [{b} + 16]\n",
"vpbroadcastd zmm26, dword ptr [{b} + 20]\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k} + 128]{{1to16}}\n",
"vpdpwssd zmm25, {x0}, dword ptr [{k} + 160]{{1to16}}\n",
"vpdpwssd zmm26, {x0}, dword ptr [{k} + 192]{{1to16}}\n",
"prefetchw [{a} + 448]\n",
"vmovdqa64 {x0}, zmmword ptr [{w} - 6912]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k} + 132]{{1to16}}\n",
"vpdpwssd zmm25, {x1}, dword ptr [{k} + 164]{{1to16}}\n",
"vpdpwssd zmm26, {x1}, dword ptr [{k} + 196]{{1to16}}\n",
"prefetchw [{a} + 512]\n",
"vmovdqa64 {x1}, zmmword ptr [{w} - 5184]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k} + 136]{{1to16}}\n",
"vpdpwssd zmm25, {x2}, dword ptr [{k} + 168]{{1to16}}\n",
"vpdpwssd zmm26, {x2}, dword ptr [{k} + 200]{{1to16}}\n",
"prefetchw [{a} + 576]\n",
"vmovdqa64 {x2}, zmmword ptr [{w} - 3456]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k} + 140]{{1to16}}\n",
"vpdpwssd zmm25, {x3}, dword ptr [{k} + 172]{{1to16}}\n",
"vpdpwssd zmm26, {x3}, dword ptr [{k} + 204]{{1to16}}\n",
"prefetchw [{a} + 640]\n",
"vmovdqa64 {x3}, zmmword ptr [{w} - 1728]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k} + 144]{{1to16}}\n",
"vpdpwssd zmm25, {x4}, dword ptr [{k} + 176]{{1to16}}\n",
"vpdpwssd zmm26, {x4}, dword ptr [{k} + 208]{{1to16}}\n",
"prefetchw [{a} + 704]\n",
"vmovdqa64 {x4}, zmmword ptr [{w}]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k} + 148]{{1to16}}\n",
"vpdpwssd zmm25, {x5}, dword ptr [{k} + 180]{{1to16}}\n",
"vpdpwssd zmm26, {x5}, dword ptr [{k} + 212]{{1to16}}\n",
"prefetchw [{a} + 768]\n",
"vmovdqa64 {x5}, zmmword ptr [{w} + 1728]\n",
"vpdpwssd zmm20, {x6}, dword ptr [{k} + 24]{{1to16}}\n",
"vpdpwssd zmm21, {x6}, dword ptr [{k} + 56]{{1to16}}\n",
"vpdpwssd zmm22, {x6}, dword ptr [{k} + 88]{{1to16}}\n",
"vpdpwssd zmm23, {x6}, dword ptr [{k} + 120]{{1to16}}\n",
"vpdpwssd zmm24, {x6}, dword ptr [{k} + 152]{{1to16}}\n",
"vpdpwssd zmm25, {x6}, dword ptr [{k} + 184]{{1to16}}\n",
"vpdpwssd zmm26, {x6}, dword ptr [{k} + 216]{{1to16}}\n",
"prefetchw [{a} + 832]\n",
"vmovdqa64 zmm30, zmmword ptr [{w} + 3456]\n",
"vpdpwssd zmm20, {x7}, dword ptr [{k} + 28]{{1to16}}\n",
"vpdpwssd zmm21, {x7}, dword ptr [{k} + 60]{{1to16}}\n",
"vpdpwssd zmm22, {x7}, dword ptr [{k} + 92]{{1to16}}\n",
"vpdpwssd zmm23, {x7}, dword ptr [{k} + 124]{{1to16}}\n",
"vpdpwssd zmm24, {x7}, dword ptr [{k} + 156]{{1to16}}\n",
"vpdpwssd zmm25, {x7}, dword ptr [{k} + 188]{{1to16}}\n",
"vpdpwssd zmm26, {x7}, dword ptr [{k} + 220]{{1to16}}\n",
"vmovdqa64 zmm29, zmmword ptr [{w} + 5184]\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k2} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k2} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k2} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k2} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k2} + 128]{{1to16}}\n",
"vpdpwssd zmm25, {x0}, dword ptr [{k2} + 160]{{1to16}}\n",
"vpdpwssd zmm26, {x0}, dword ptr [{k2} + 192]{{1to16}}\n",
"prefetcht0 [{k} + 1120]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k2} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k2} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k2} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k2} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k2} + 132]{{1to16}}\n",
"vpdpwssd zmm25, {x1}, dword ptr [{k2} + 164]{{1to16}}\n",
"vpdpwssd zmm26, {x1}, dword ptr [{k2} + 196]{{1to16}}\n",
"prefetcht0 [{k2} + 1120]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k2} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k2} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k2} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k2} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k2} + 136]{{1to16}}\n",
"vpdpwssd zmm25, {x2}, dword ptr [{k2} + 168]{{1to16}}\n",
"vpdpwssd zmm26, {x2}, dword ptr [{k2} + 200]{{1to16}}\n",
"prefetcht0 [{k} + 1184]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k2} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k2} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k2} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k2} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k2} + 140]{{1to16}}\n",
"vpdpwssd zmm25, {x3}, dword ptr [{k2} + 172]{{1to16}}\n",
"vpdpwssd zmm26, {x3}, dword ptr [{k2} + 204]{{1to16}}\n",
"prefetcht0 [{k2} + 1184]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k2} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k2} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k2} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k2} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k2} + 144]{{1to16}}\n",
"vpdpwssd zmm25, {x4}, dword ptr [{k2} + 176]{{1to16}}\n",
"vpdpwssd zmm26, {x4}, dword ptr [{k2} + 208]{{1to16}}\n",
"prefetcht0 [{k} + 1248]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k2} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k2} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k2} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k2} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k2} + 148]{{1to16}}\n",
"vpdpwssd zmm25, {x5}, dword ptr [{k2} + 180]{{1to16}}\n",
"vpdpwssd zmm26, {x5}, dword ptr [{k2} + 212]{{1to16}}\n",
"prefetcht0 [{k2} + 1248]\n",
"vpdpwssd zmm20, zmm30, dword ptr [{k2} + 24]{{1to16}}\n",
"vpdpwssd zmm21, zmm30, dword ptr [{k2} + 56]{{1to16}}\n",
"vpdpwssd zmm22, zmm30, dword ptr [{k2} + 88]{{1to16}}\n",
"vpdpwssd zmm23, zmm30, dword ptr [{k2} + 120]{{1to16}}\n",
"vpdpwssd zmm24, zmm30, dword ptr [{k2} + 152]{{1to16}}\n",
"vpdpwssd zmm25, zmm30, dword ptr [{k2} + 184]{{1to16}}\n",
"vpdpwssd zmm26, zmm30, dword ptr [{k2} + 216]{{1to16}}\n",
"prefetcht0 [{k} + 1312]\n",
"vpdpwssd zmm20, zmm29, dword ptr [{k2} + 28]{{1to16}}\n",
"vpdpwssd zmm21, zmm29, dword ptr [{k2} + 60]{{1to16}}\n",
"vpdpwssd zmm22, zmm29, dword ptr [{k2} + 92]{{1to16}}\n",
"vpdpwssd zmm23, zmm29, dword ptr [{k2} + 124]{{1to16}}\n",
"vpdpwssd zmm24, zmm29, dword ptr [{k2} + 156]{{1to16}}\n",
"vpdpwssd zmm25, zmm29, dword ptr [{k2} + 188]{{1to16}}\n",
"vpdpwssd zmm26, zmm29, dword ptr [{k2} + 220]{{1to16}}\n",
"prefetcht0 [{k2} + 1312]\n",
"vpxord zmm29, zmm20, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 0], zmm29\n",
"vpxord zmm29, zmm21, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 64], zmm29\n",
"vpxord zmm29, zmm22, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 128], zmm29\n",
"vpxord zmm29, zmm23, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 192], zmm29\n",
"vpxord zmm29, zmm24, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 256], zmm29\n",
"vpxord zmm29, zmm25, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 320], zmm29\n",
"vpxord zmm29, zmm26, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 384], zmm29\n",
) };
 (plain_first) => { concat!(
"vmovdqa64 zmm20, zmmword ptr [{a} + 0]\n",
"vpbroadcastd zmm21, dword ptr [{b} + 0]\n",
"vpbroadcastd zmm22, dword ptr [{b} + 4]\n",
"vpbroadcastd zmm23, dword ptr [{b} + 8]\n",
"vpbroadcastd zmm24, dword ptr [{b} + 12]\n",
"vpbroadcastd zmm25, dword ptr [{b} + 16]\n",
"vpbroadcastd zmm26, dword ptr [{b} + 20]\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k} + 128]{{1to16}}\n",
"vpdpwssd zmm25, {x0}, dword ptr [{k} + 160]{{1to16}}\n",
"vpdpwssd zmm26, {x0}, dword ptr [{k} + 192]{{1to16}}\n",
"prefetchw [{a} + 448]\n",
"vmovdqa64 {x0}, zmmword ptr [{w} - 6912]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k} + 132]{{1to16}}\n",
"vpdpwssd zmm25, {x1}, dword ptr [{k} + 164]{{1to16}}\n",
"vpdpwssd zmm26, {x1}, dword ptr [{k} + 196]{{1to16}}\n",
"prefetchw [{a} + 512]\n",
"vmovdqa64 {x1}, zmmword ptr [{w} - 5184]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k} + 136]{{1to16}}\n",
"vpdpwssd zmm25, {x2}, dword ptr [{k} + 168]{{1to16}}\n",
"vpdpwssd zmm26, {x2}, dword ptr [{k} + 200]{{1to16}}\n",
"prefetchw [{a} + 576]\n",
"vmovdqa64 {x2}, zmmword ptr [{w} - 3456]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k} + 140]{{1to16}}\n",
"vpdpwssd zmm25, {x3}, dword ptr [{k} + 172]{{1to16}}\n",
"vpdpwssd zmm26, {x3}, dword ptr [{k} + 204]{{1to16}}\n",
"prefetchw [{a} + 640]\n",
"vmovdqa64 {x3}, zmmword ptr [{w} - 1728]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k} + 144]{{1to16}}\n",
"vpdpwssd zmm25, {x4}, dword ptr [{k} + 176]{{1to16}}\n",
"vpdpwssd zmm26, {x4}, dword ptr [{k} + 208]{{1to16}}\n",
"prefetchw [{a} + 704]\n",
"vmovdqa64 {x4}, zmmword ptr [{w}]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k} + 148]{{1to16}}\n",
"vpdpwssd zmm25, {x5}, dword ptr [{k} + 180]{{1to16}}\n",
"vpdpwssd zmm26, {x5}, dword ptr [{k} + 212]{{1to16}}\n",
"prefetchw [{a} + 768]\n",
"vmovdqa64 {x5}, zmmword ptr [{w} + 1728]\n",
"vpdpwssd zmm20, {x6}, dword ptr [{k} + 24]{{1to16}}\n",
"vpdpwssd zmm21, {x6}, dword ptr [{k} + 56]{{1to16}}\n",
"vpdpwssd zmm22, {x6}, dword ptr [{k} + 88]{{1to16}}\n",
"vpdpwssd zmm23, {x6}, dword ptr [{k} + 120]{{1to16}}\n",
"vpdpwssd zmm24, {x6}, dword ptr [{k} + 152]{{1to16}}\n",
"vpdpwssd zmm25, {x6}, dword ptr [{k} + 184]{{1to16}}\n",
"vpdpwssd zmm26, {x6}, dword ptr [{k} + 216]{{1to16}}\n",
"prefetchw [{a} + 832]\n",
"vmovdqa64 zmm30, zmmword ptr [{w} + 3456]\n",
"vpdpwssd zmm20, {x7}, dword ptr [{k} + 28]{{1to16}}\n",
"vpdpwssd zmm21, {x7}, dword ptr [{k} + 60]{{1to16}}\n",
"vpdpwssd zmm22, {x7}, dword ptr [{k} + 92]{{1to16}}\n",
"vpdpwssd zmm23, {x7}, dword ptr [{k} + 124]{{1to16}}\n",
"vpdpwssd zmm24, {x7}, dword ptr [{k} + 156]{{1to16}}\n",
"vpdpwssd zmm25, {x7}, dword ptr [{k} + 188]{{1to16}}\n",
"vpdpwssd zmm26, {x7}, dword ptr [{k} + 220]{{1to16}}\n",
"vmovdqa64 zmm29, zmmword ptr [{w} + 5184]\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k2} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k2} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k2} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k2} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k2} + 128]{{1to16}}\n",
"vpdpwssd zmm25, {x0}, dword ptr [{k2} + 160]{{1to16}}\n",
"vpdpwssd zmm26, {x0}, dword ptr [{k2} + 192]{{1to16}}\n",
"prefetcht0 [{k} + 1120]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k2} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k2} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k2} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k2} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k2} + 132]{{1to16}}\n",
"vpdpwssd zmm25, {x1}, dword ptr [{k2} + 164]{{1to16}}\n",
"vpdpwssd zmm26, {x1}, dword ptr [{k2} + 196]{{1to16}}\n",
"prefetcht0 [{k2} + 1120]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k2} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k2} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k2} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k2} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k2} + 136]{{1to16}}\n",
"vpdpwssd zmm25, {x2}, dword ptr [{k2} + 168]{{1to16}}\n",
"vpdpwssd zmm26, {x2}, dword ptr [{k2} + 200]{{1to16}}\n",
"prefetcht0 [{k} + 1184]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k2} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k2} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k2} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k2} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k2} + 140]{{1to16}}\n",
"vpdpwssd zmm25, {x3}, dword ptr [{k2} + 172]{{1to16}}\n",
"vpdpwssd zmm26, {x3}, dword ptr [{k2} + 204]{{1to16}}\n",
"prefetcht0 [{k2} + 1184]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k2} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k2} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k2} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k2} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k2} + 144]{{1to16}}\n",
"vpdpwssd zmm25, {x4}, dword ptr [{k2} + 176]{{1to16}}\n",
"vpdpwssd zmm26, {x4}, dword ptr [{k2} + 208]{{1to16}}\n",
"prefetcht0 [{k} + 1248]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k2} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k2} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k2} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k2} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k2} + 148]{{1to16}}\n",
"vpdpwssd zmm25, {x5}, dword ptr [{k2} + 180]{{1to16}}\n",
"vpdpwssd zmm26, {x5}, dword ptr [{k2} + 212]{{1to16}}\n",
"prefetcht0 [{k2} + 1248]\n",
"vpdpwssd zmm20, zmm30, dword ptr [{k2} + 24]{{1to16}}\n",
"vpdpwssd zmm21, zmm30, dword ptr [{k2} + 56]{{1to16}}\n",
"vpdpwssd zmm22, zmm30, dword ptr [{k2} + 88]{{1to16}}\n",
"vpdpwssd zmm23, zmm30, dword ptr [{k2} + 120]{{1to16}}\n",
"vpdpwssd zmm24, zmm30, dword ptr [{k2} + 152]{{1to16}}\n",
"vpdpwssd zmm25, zmm30, dword ptr [{k2} + 184]{{1to16}}\n",
"vpdpwssd zmm26, zmm30, dword ptr [{k2} + 216]{{1to16}}\n",
"prefetcht0 [{k} + 1312]\n",
"vpdpwssd zmm20, zmm29, dword ptr [{k2} + 28]{{1to16}}\n",
"vpdpwssd zmm21, zmm29, dword ptr [{k2} + 60]{{1to16}}\n",
"vpdpwssd zmm22, zmm29, dword ptr [{k2} + 92]{{1to16}}\n",
"vpdpwssd zmm23, zmm29, dword ptr [{k2} + 124]{{1to16}}\n",
"vpdpwssd zmm24, zmm29, dword ptr [{k2} + 156]{{1to16}}\n",
"vpdpwssd zmm25, zmm29, dword ptr [{k2} + 188]{{1to16}}\n",
"vpdpwssd zmm26, zmm29, dword ptr [{k2} + 220]{{1to16}}\n",
"prefetcht0 [{k2} + 1312]\n",
"vmovdqa64 zmmword ptr [{a} + 0], zmm20\n",
"vmovdqa64 zmmword ptr [{a} + 64], zmm21\n",
"vmovdqa64 zmmword ptr [{a} + 128], zmm22\n",
"vmovdqa64 zmmword ptr [{a} + 192], zmm23\n",
"vmovdqa64 zmmword ptr [{a} + 256], zmm24\n",
"vmovdqa64 zmmword ptr [{a} + 320], zmm25\n",
"vmovdqa64 zmmword ptr [{a} + 384], zmm26\n",
) };
}

macro_rules! sms_wide32_7 {
 (plain) => { concat!(
"vmovdqa64 zmm20, zmmword ptr [{a} + 0]\n",
"vmovdqa64 zmm21, zmmword ptr [{a} + 64]\n",
"vmovdqa64 zmm22, zmmword ptr [{a} + 128]\n",
"vmovdqa64 zmm23, zmmword ptr [{a} + 192]\n",
"vmovdqa64 zmm24, zmmword ptr [{a} + 256]\n",
"vmovdqa64 zmm25, zmmword ptr [{a} + 320]\n",
"vmovdqa64 zmm26, zmmword ptr [{a} + 384]\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k} + 128]{{1to16}}\n",
"vpdpwssd zmm25, {x0}, dword ptr [{k} + 160]{{1to16}}\n",
"vpdpwssd zmm26, {x0}, dword ptr [{k} + 192]{{1to16}}\n",
"prefetcht0 [{k} + 1120]\n",
"vmovdqa64 {x0}, zmmword ptr [{w} - 6912]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k} + 132]{{1to16}}\n",
"vpdpwssd zmm25, {x1}, dword ptr [{k} + 164]{{1to16}}\n",
"vpdpwssd zmm26, {x1}, dword ptr [{k} + 196]{{1to16}}\n",
"prefetcht0 [{k2} + 1120]\n",
"vmovdqa64 {x1}, zmmword ptr [{w} - 5184]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k} + 136]{{1to16}}\n",
"vpdpwssd zmm25, {x2}, dword ptr [{k} + 168]{{1to16}}\n",
"vpdpwssd zmm26, {x2}, dword ptr [{k} + 200]{{1to16}}\n",
"prefetcht0 [{k} + 1184]\n",
"vmovdqa64 {x2}, zmmword ptr [{w} - 3456]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k} + 140]{{1to16}}\n",
"vpdpwssd zmm25, {x3}, dword ptr [{k} + 172]{{1to16}}\n",
"vpdpwssd zmm26, {x3}, dword ptr [{k} + 204]{{1to16}}\n",
"prefetcht0 [{k2} + 1184]\n",
"vmovdqa64 {x3}, zmmword ptr [{w} - 1728]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k} + 144]{{1to16}}\n",
"vpdpwssd zmm25, {x4}, dword ptr [{k} + 176]{{1to16}}\n",
"vpdpwssd zmm26, {x4}, dword ptr [{k} + 208]{{1to16}}\n",
"prefetcht0 [{k} + 1248]\n",
"vmovdqa64 {x4}, zmmword ptr [{w}]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k} + 148]{{1to16}}\n",
"vpdpwssd zmm25, {x5}, dword ptr [{k} + 180]{{1to16}}\n",
"vpdpwssd zmm26, {x5}, dword ptr [{k} + 212]{{1to16}}\n",
"prefetcht0 [{k2} + 1248]\n",
"vmovdqa64 {x5}, zmmword ptr [{w} + 1728]\n",
"vpdpwssd zmm20, {x6}, dword ptr [{k} + 24]{{1to16}}\n",
"vpdpwssd zmm21, {x6}, dword ptr [{k} + 56]{{1to16}}\n",
"vpdpwssd zmm22, {x6}, dword ptr [{k} + 88]{{1to16}}\n",
"vpdpwssd zmm23, {x6}, dword ptr [{k} + 120]{{1to16}}\n",
"vpdpwssd zmm24, {x6}, dword ptr [{k} + 152]{{1to16}}\n",
"vpdpwssd zmm25, {x6}, dword ptr [{k} + 184]{{1to16}}\n",
"vpdpwssd zmm26, {x6}, dword ptr [{k} + 216]{{1to16}}\n",
"prefetcht0 [{k} + 1312]\n",
"vmovdqa64 zmm30, zmmword ptr [{w} + 3456]\n",
"vpdpwssd zmm20, {x7}, dword ptr [{k} + 28]{{1to16}}\n",
"vpdpwssd zmm21, {x7}, dword ptr [{k} + 60]{{1to16}}\n",
"vpdpwssd zmm22, {x7}, dword ptr [{k} + 92]{{1to16}}\n",
"vpdpwssd zmm23, {x7}, dword ptr [{k} + 124]{{1to16}}\n",
"vpdpwssd zmm24, {x7}, dword ptr [{k} + 156]{{1to16}}\n",
"vpdpwssd zmm25, {x7}, dword ptr [{k} + 188]{{1to16}}\n",
"vpdpwssd zmm26, {x7}, dword ptr [{k} + 220]{{1to16}}\n",
"prefetcht0 [{k2} + 1312]\n",
"vmovdqa64 zmm29, zmmword ptr [{w} + 5184]\n",
"add {w}, 13824\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k2} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k2} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k2} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k2} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k2} + 128]{{1to16}}\n",
"vpdpwssd zmm25, {x0}, dword ptr [{k2} + 160]{{1to16}}\n",
"vpdpwssd zmm26, {x0}, dword ptr [{k2} + 192]{{1to16}}\n",
"vmovdqa64 {x0}, zmmword ptr [{w} - 6912]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k2} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k2} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k2} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k2} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k2} + 132]{{1to16}}\n",
"vpdpwssd zmm25, {x1}, dword ptr [{k2} + 164]{{1to16}}\n",
"vpdpwssd zmm26, {x1}, dword ptr [{k2} + 196]{{1to16}}\n",
"vmovdqa64 {x1}, zmmword ptr [{w} - 5184]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k2} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k2} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k2} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k2} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k2} + 136]{{1to16}}\n",
"vpdpwssd zmm25, {x2}, dword ptr [{k2} + 168]{{1to16}}\n",
"vpdpwssd zmm26, {x2}, dword ptr [{k2} + 200]{{1to16}}\n",
"vmovdqa64 {x2}, zmmword ptr [{w} - 3456]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k2} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k2} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k2} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k2} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k2} + 140]{{1to16}}\n",
"vpdpwssd zmm25, {x3}, dword ptr [{k2} + 172]{{1to16}}\n",
"vpdpwssd zmm26, {x3}, dword ptr [{k2} + 204]{{1to16}}\n",
"vmovdqa64 {x3}, zmmword ptr [{w} - 1728]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k2} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k2} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k2} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k2} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k2} + 144]{{1to16}}\n",
"vpdpwssd zmm25, {x4}, dword ptr [{k2} + 176]{{1to16}}\n",
"vpdpwssd zmm26, {x4}, dword ptr [{k2} + 208]{{1to16}}\n",
"vmovdqa64 {x4}, zmmword ptr [{w}]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k2} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k2} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k2} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k2} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k2} + 148]{{1to16}}\n",
"vpdpwssd zmm25, {x5}, dword ptr [{k2} + 180]{{1to16}}\n",
"vpdpwssd zmm26, {x5}, dword ptr [{k2} + 212]{{1to16}}\n",
"vmovdqa64 {x5}, zmmword ptr [{w} + 1728]\n",
"vpdpwssd zmm20, zmm30, dword ptr [{k2} + 24]{{1to16}}\n",
"vpdpwssd zmm21, zmm30, dword ptr [{k2} + 56]{{1to16}}\n",
"vpdpwssd zmm22, zmm30, dword ptr [{k2} + 88]{{1to16}}\n",
"vpdpwssd zmm23, zmm30, dword ptr [{k2} + 120]{{1to16}}\n",
"vpdpwssd zmm24, zmm30, dword ptr [{k2} + 152]{{1to16}}\n",
"vpdpwssd zmm25, zmm30, dword ptr [{k2} + 184]{{1to16}}\n",
"vpdpwssd zmm26, zmm30, dword ptr [{k2} + 216]{{1to16}}\n",
"vmovdqa64 {x6}, zmmword ptr [{w} + 3456]\n",
"vpdpwssd zmm20, zmm29, dword ptr [{k2} + 28]{{1to16}}\n",
"vpdpwssd zmm21, zmm29, dword ptr [{k2} + 60]{{1to16}}\n",
"vpdpwssd zmm22, zmm29, dword ptr [{k2} + 92]{{1to16}}\n",
"vpdpwssd zmm23, zmm29, dword ptr [{k2} + 124]{{1to16}}\n",
"vpdpwssd zmm24, zmm29, dword ptr [{k2} + 156]{{1to16}}\n",
"vpdpwssd zmm25, zmm29, dword ptr [{k2} + 188]{{1to16}}\n",
"vpdpwssd zmm26, zmm29, dword ptr [{k2} + 220]{{1to16}}\n",
"vmovdqa64 {x7}, zmmword ptr [{w} + 5184]\n",
"add {k}, 290304\n",
"add {k2}, 290304\n",
"add {w}, 13824\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k} + 128]{{1to16}}\n",
"vpdpwssd zmm25, {x0}, dword ptr [{k} + 160]{{1to16}}\n",
"vpdpwssd zmm26, {x0}, dword ptr [{k} + 192]{{1to16}}\n",
"prefetcht0 [{k} + 1120]\n",
"vmovdqa64 {x0}, zmmword ptr [{w} - 6912]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k} + 132]{{1to16}}\n",
"vpdpwssd zmm25, {x1}, dword ptr [{k} + 164]{{1to16}}\n",
"vpdpwssd zmm26, {x1}, dword ptr [{k} + 196]{{1to16}}\n",
"prefetcht0 [{k2} + 1120]\n",
"vmovdqa64 {x1}, zmmword ptr [{w} - 5184]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k} + 136]{{1to16}}\n",
"vpdpwssd zmm25, {x2}, dword ptr [{k} + 168]{{1to16}}\n",
"vpdpwssd zmm26, {x2}, dword ptr [{k} + 200]{{1to16}}\n",
"prefetcht0 [{k} + 1184]\n",
"vmovdqa64 {x2}, zmmword ptr [{w} - 3456]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k} + 140]{{1to16}}\n",
"vpdpwssd zmm25, {x3}, dword ptr [{k} + 172]{{1to16}}\n",
"vpdpwssd zmm26, {x3}, dword ptr [{k} + 204]{{1to16}}\n",
"prefetcht0 [{k2} + 1184]\n",
"vmovdqa64 {x3}, zmmword ptr [{w} - 1728]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k} + 144]{{1to16}}\n",
"vpdpwssd zmm25, {x4}, dword ptr [{k} + 176]{{1to16}}\n",
"vpdpwssd zmm26, {x4}, dword ptr [{k} + 208]{{1to16}}\n",
"prefetcht0 [{k} + 1248]\n",
"vmovdqa64 {x4}, zmmword ptr [{w}]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k} + 148]{{1to16}}\n",
"vpdpwssd zmm25, {x5}, dword ptr [{k} + 180]{{1to16}}\n",
"vpdpwssd zmm26, {x5}, dword ptr [{k} + 212]{{1to16}}\n",
"prefetcht0 [{k2} + 1248]\n",
"vmovdqa64 {x5}, zmmword ptr [{w} + 1728]\n",
"vpdpwssd zmm20, {x6}, dword ptr [{k} + 24]{{1to16}}\n",
"vpdpwssd zmm21, {x6}, dword ptr [{k} + 56]{{1to16}}\n",
"vpdpwssd zmm22, {x6}, dword ptr [{k} + 88]{{1to16}}\n",
"vpdpwssd zmm23, {x6}, dword ptr [{k} + 120]{{1to16}}\n",
"vpdpwssd zmm24, {x6}, dword ptr [{k} + 152]{{1to16}}\n",
"vpdpwssd zmm25, {x6}, dword ptr [{k} + 184]{{1to16}}\n",
"vpdpwssd zmm26, {x6}, dword ptr [{k} + 216]{{1to16}}\n",
"prefetcht0 [{k} + 1312]\n",
"vmovdqa64 zmm30, zmmword ptr [{w} + 3456]\n",
"vpdpwssd zmm20, {x7}, dword ptr [{k} + 28]{{1to16}}\n",
"vpdpwssd zmm21, {x7}, dword ptr [{k} + 60]{{1to16}}\n",
"vpdpwssd zmm22, {x7}, dword ptr [{k} + 92]{{1to16}}\n",
"vpdpwssd zmm23, {x7}, dword ptr [{k} + 124]{{1to16}}\n",
"vpdpwssd zmm24, {x7}, dword ptr [{k} + 156]{{1to16}}\n",
"vpdpwssd zmm25, {x7}, dword ptr [{k} + 188]{{1to16}}\n",
"vpdpwssd zmm26, {x7}, dword ptr [{k} + 220]{{1to16}}\n",
"prefetcht0 [{k2} + 1312]\n",
"vmovdqa64 zmm29, zmmword ptr [{w} + 5184]\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k2} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k2} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k2} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k2} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k2} + 128]{{1to16}}\n",
"vpdpwssd zmm25, {x0}, dword ptr [{k2} + 160]{{1to16}}\n",
"vpdpwssd zmm26, {x0}, dword ptr [{k2} + 192]{{1to16}}\n",
"prefetchw [{a} + 448]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k2} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k2} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k2} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k2} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k2} + 132]{{1to16}}\n",
"vpdpwssd zmm25, {x1}, dword ptr [{k2} + 164]{{1to16}}\n",
"vpdpwssd zmm26, {x1}, dword ptr [{k2} + 196]{{1to16}}\n",
"prefetchw [{a} + 512]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k2} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k2} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k2} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k2} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k2} + 136]{{1to16}}\n",
"vpdpwssd zmm25, {x2}, dword ptr [{k2} + 168]{{1to16}}\n",
"vpdpwssd zmm26, {x2}, dword ptr [{k2} + 200]{{1to16}}\n",
"prefetchw [{a} + 576]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k2} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k2} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k2} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k2} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k2} + 140]{{1to16}}\n",
"vpdpwssd zmm25, {x3}, dword ptr [{k2} + 172]{{1to16}}\n",
"vpdpwssd zmm26, {x3}, dword ptr [{k2} + 204]{{1to16}}\n",
"prefetchw [{a} + 640]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k2} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k2} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k2} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k2} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k2} + 144]{{1to16}}\n",
"vpdpwssd zmm25, {x4}, dword ptr [{k2} + 176]{{1to16}}\n",
"vpdpwssd zmm26, {x4}, dword ptr [{k2} + 208]{{1to16}}\n",
"prefetchw [{a} + 704]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k2} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k2} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k2} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k2} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k2} + 148]{{1to16}}\n",
"vpdpwssd zmm25, {x5}, dword ptr [{k2} + 180]{{1to16}}\n",
"vpdpwssd zmm26, {x5}, dword ptr [{k2} + 212]{{1to16}}\n",
"prefetchw [{a} + 768]\n",
"vpdpwssd zmm20, zmm30, dword ptr [{k2} + 24]{{1to16}}\n",
"vpdpwssd zmm21, zmm30, dword ptr [{k2} + 56]{{1to16}}\n",
"vpdpwssd zmm22, zmm30, dword ptr [{k2} + 88]{{1to16}}\n",
"vpdpwssd zmm23, zmm30, dword ptr [{k2} + 120]{{1to16}}\n",
"vpdpwssd zmm24, zmm30, dword ptr [{k2} + 152]{{1to16}}\n",
"vpdpwssd zmm25, zmm30, dword ptr [{k2} + 184]{{1to16}}\n",
"vpdpwssd zmm26, zmm30, dword ptr [{k2} + 216]{{1to16}}\n",
"prefetchw [{a} + 832]\n",
"vpdpwssd zmm20, zmm29, dword ptr [{k2} + 28]{{1to16}}\n",
"vpdpwssd zmm21, zmm29, dword ptr [{k2} + 60]{{1to16}}\n",
"vpdpwssd zmm22, zmm29, dword ptr [{k2} + 92]{{1to16}}\n",
"vpdpwssd zmm23, zmm29, dword ptr [{k2} + 124]{{1to16}}\n",
"vpdpwssd zmm24, zmm29, dword ptr [{k2} + 156]{{1to16}}\n",
"vpdpwssd zmm25, zmm29, dword ptr [{k2} + 188]{{1to16}}\n",
"vpdpwssd zmm26, zmm29, dword ptr [{k2} + 220]{{1to16}}\n",
"vmovdqa64 zmmword ptr [{a} + 0], zmm20\n",
"vmovdqa64 zmmword ptr [{a} + 64], zmm21\n",
"vmovdqa64 zmmword ptr [{a} + 128], zmm22\n",
"vmovdqa64 zmmword ptr [{a} + 192], zmm23\n",
"vmovdqa64 zmmword ptr [{a} + 256], zmm24\n",
"vmovdqa64 zmmword ptr [{a} + 320], zmm25\n",
"vmovdqa64 zmmword ptr [{a} + 384], zmm26\n",
) };
 (reduce) => { concat!(
"vmovdqa64 zmm20, zmmword ptr [{a} + 0]\n",
"vmovdqa64 zmm21, zmmword ptr [{a} + 64]\n",
"vmovdqa64 zmm22, zmmword ptr [{a} + 128]\n",
"vmovdqa64 zmm23, zmmword ptr [{a} + 192]\n",
"vmovdqa64 zmm24, zmmword ptr [{a} + 256]\n",
"vmovdqa64 zmm25, zmmword ptr [{a} + 320]\n",
"vmovdqa64 zmm26, zmmword ptr [{a} + 384]\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k} + 128]{{1to16}}\n",
"vpdpwssd zmm25, {x0}, dword ptr [{k} + 160]{{1to16}}\n",
"vpdpwssd zmm26, {x0}, dword ptr [{k} + 192]{{1to16}}\n",
"prefetcht0 [{k} + 1120]\n",
"vmovdqa64 {x0}, zmmword ptr [{w} - 6912]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k} + 132]{{1to16}}\n",
"vpdpwssd zmm25, {x1}, dword ptr [{k} + 164]{{1to16}}\n",
"vpdpwssd zmm26, {x1}, dword ptr [{k} + 196]{{1to16}}\n",
"prefetcht0 [{k2} + 1120]\n",
"vmovdqa64 {x1}, zmmword ptr [{w} - 5184]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k} + 136]{{1to16}}\n",
"vpdpwssd zmm25, {x2}, dword ptr [{k} + 168]{{1to16}}\n",
"vpdpwssd zmm26, {x2}, dword ptr [{k} + 200]{{1to16}}\n",
"prefetcht0 [{k} + 1184]\n",
"vmovdqa64 {x2}, zmmword ptr [{w} - 3456]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k} + 140]{{1to16}}\n",
"vpdpwssd zmm25, {x3}, dword ptr [{k} + 172]{{1to16}}\n",
"vpdpwssd zmm26, {x3}, dword ptr [{k} + 204]{{1to16}}\n",
"prefetcht0 [{k2} + 1184]\n",
"vmovdqa64 {x3}, zmmword ptr [{w} - 1728]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k} + 144]{{1to16}}\n",
"vpdpwssd zmm25, {x4}, dword ptr [{k} + 176]{{1to16}}\n",
"vpdpwssd zmm26, {x4}, dword ptr [{k} + 208]{{1to16}}\n",
"prefetcht0 [{k} + 1248]\n",
"vmovdqa64 {x4}, zmmword ptr [{w}]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k} + 148]{{1to16}}\n",
"vpdpwssd zmm25, {x5}, dword ptr [{k} + 180]{{1to16}}\n",
"vpdpwssd zmm26, {x5}, dword ptr [{k} + 212]{{1to16}}\n",
"prefetcht0 [{k2} + 1248]\n",
"vmovdqa64 {x5}, zmmword ptr [{w} + 1728]\n",
"vpdpwssd zmm20, {x6}, dword ptr [{k} + 24]{{1to16}}\n",
"vpdpwssd zmm21, {x6}, dword ptr [{k} + 56]{{1to16}}\n",
"vpdpwssd zmm22, {x6}, dword ptr [{k} + 88]{{1to16}}\n",
"vpdpwssd zmm23, {x6}, dword ptr [{k} + 120]{{1to16}}\n",
"vpdpwssd zmm24, {x6}, dword ptr [{k} + 152]{{1to16}}\n",
"vpdpwssd zmm25, {x6}, dword ptr [{k} + 184]{{1to16}}\n",
"vpdpwssd zmm26, {x6}, dword ptr [{k} + 216]{{1to16}}\n",
"prefetcht0 [{k} + 1312]\n",
"vmovdqa64 zmm30, zmmword ptr [{w} + 3456]\n",
"vpdpwssd zmm20, {x7}, dword ptr [{k} + 28]{{1to16}}\n",
"vpdpwssd zmm21, {x7}, dword ptr [{k} + 60]{{1to16}}\n",
"vpdpwssd zmm22, {x7}, dword ptr [{k} + 92]{{1to16}}\n",
"vpdpwssd zmm23, {x7}, dword ptr [{k} + 124]{{1to16}}\n",
"vpdpwssd zmm24, {x7}, dword ptr [{k} + 156]{{1to16}}\n",
"vpdpwssd zmm25, {x7}, dword ptr [{k} + 188]{{1to16}}\n",
"vpdpwssd zmm26, {x7}, dword ptr [{k} + 220]{{1to16}}\n",
"prefetcht0 [{k2} + 1312]\n",
"vmovdqa64 zmm29, zmmword ptr [{w} + 5184]\n",
"add {w}, 13824\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k2} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k2} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k2} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k2} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k2} + 128]{{1to16}}\n",
"vpdpwssd zmm25, {x0}, dword ptr [{k2} + 160]{{1to16}}\n",
"vpdpwssd zmm26, {x0}, dword ptr [{k2} + 192]{{1to16}}\n",
"vmovdqa64 {x0}, zmmword ptr [{w} - 6912]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k2} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k2} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k2} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k2} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k2} + 132]{{1to16}}\n",
"vpdpwssd zmm25, {x1}, dword ptr [{k2} + 164]{{1to16}}\n",
"vpdpwssd zmm26, {x1}, dword ptr [{k2} + 196]{{1to16}}\n",
"vmovdqa64 {x1}, zmmword ptr [{w} - 5184]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k2} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k2} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k2} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k2} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k2} + 136]{{1to16}}\n",
"vpdpwssd zmm25, {x2}, dword ptr [{k2} + 168]{{1to16}}\n",
"vpdpwssd zmm26, {x2}, dword ptr [{k2} + 200]{{1to16}}\n",
"vmovdqa64 {x2}, zmmword ptr [{w} - 3456]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k2} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k2} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k2} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k2} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k2} + 140]{{1to16}}\n",
"vpdpwssd zmm25, {x3}, dword ptr [{k2} + 172]{{1to16}}\n",
"vpdpwssd zmm26, {x3}, dword ptr [{k2} + 204]{{1to16}}\n",
"vmovdqa64 {x3}, zmmword ptr [{w} - 1728]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k2} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k2} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k2} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k2} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k2} + 144]{{1to16}}\n",
"vpdpwssd zmm25, {x4}, dword ptr [{k2} + 176]{{1to16}}\n",
"vpdpwssd zmm26, {x4}, dword ptr [{k2} + 208]{{1to16}}\n",
"vmovdqa64 {x4}, zmmword ptr [{w}]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k2} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k2} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k2} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k2} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k2} + 148]{{1to16}}\n",
"vpdpwssd zmm25, {x5}, dword ptr [{k2} + 180]{{1to16}}\n",
"vpdpwssd zmm26, {x5}, dword ptr [{k2} + 212]{{1to16}}\n",
"vmovdqa64 {x5}, zmmword ptr [{w} + 1728]\n",
"vpdpwssd zmm20, zmm30, dword ptr [{k2} + 24]{{1to16}}\n",
"vpdpwssd zmm21, zmm30, dword ptr [{k2} + 56]{{1to16}}\n",
"vpdpwssd zmm22, zmm30, dword ptr [{k2} + 88]{{1to16}}\n",
"vpdpwssd zmm23, zmm30, dword ptr [{k2} + 120]{{1to16}}\n",
"vpdpwssd zmm24, zmm30, dword ptr [{k2} + 152]{{1to16}}\n",
"vpdpwssd zmm25, zmm30, dword ptr [{k2} + 184]{{1to16}}\n",
"vpdpwssd zmm26, zmm30, dword ptr [{k2} + 216]{{1to16}}\n",
"vmovdqa64 {x6}, zmmword ptr [{w} + 3456]\n",
"vpdpwssd zmm20, zmm29, dword ptr [{k2} + 28]{{1to16}}\n",
"vpdpwssd zmm21, zmm29, dword ptr [{k2} + 60]{{1to16}}\n",
"vpdpwssd zmm22, zmm29, dword ptr [{k2} + 92]{{1to16}}\n",
"vpdpwssd zmm23, zmm29, dword ptr [{k2} + 124]{{1to16}}\n",
"vpdpwssd zmm24, zmm29, dword ptr [{k2} + 156]{{1to16}}\n",
"vpdpwssd zmm25, zmm29, dword ptr [{k2} + 188]{{1to16}}\n",
"vpdpwssd zmm26, zmm29, dword ptr [{k2} + 220]{{1to16}}\n",
"vmovdqa64 {x7}, zmmword ptr [{w} + 5184]\n",
"add {k}, 290304\n",
"add {k2}, 290304\n",
"add {w}, 13824\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k} + 128]{{1to16}}\n",
"vpdpwssd zmm25, {x0}, dword ptr [{k} + 160]{{1to16}}\n",
"vpdpwssd zmm26, {x0}, dword ptr [{k} + 192]{{1to16}}\n",
"prefetcht0 [{k} + 1120]\n",
"vmovdqa64 {x0}, zmmword ptr [{w} - 6912]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k} + 132]{{1to16}}\n",
"vpdpwssd zmm25, {x1}, dword ptr [{k} + 164]{{1to16}}\n",
"vpdpwssd zmm26, {x1}, dword ptr [{k} + 196]{{1to16}}\n",
"prefetcht0 [{k2} + 1120]\n",
"vmovdqa64 {x1}, zmmword ptr [{w} - 5184]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k} + 136]{{1to16}}\n",
"vpdpwssd zmm25, {x2}, dword ptr [{k} + 168]{{1to16}}\n",
"vpdpwssd zmm26, {x2}, dword ptr [{k} + 200]{{1to16}}\n",
"prefetcht0 [{k} + 1184]\n",
"vmovdqa64 {x2}, zmmword ptr [{w} - 3456]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k} + 140]{{1to16}}\n",
"vpdpwssd zmm25, {x3}, dword ptr [{k} + 172]{{1to16}}\n",
"vpdpwssd zmm26, {x3}, dword ptr [{k} + 204]{{1to16}}\n",
"prefetcht0 [{k2} + 1184]\n",
"vmovdqa64 {x3}, zmmword ptr [{w} - 1728]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k} + 144]{{1to16}}\n",
"vpdpwssd zmm25, {x4}, dword ptr [{k} + 176]{{1to16}}\n",
"vpdpwssd zmm26, {x4}, dword ptr [{k} + 208]{{1to16}}\n",
"prefetcht0 [{k} + 1248]\n",
"vmovdqa64 {x4}, zmmword ptr [{w}]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k} + 148]{{1to16}}\n",
"vpdpwssd zmm25, {x5}, dword ptr [{k} + 180]{{1to16}}\n",
"vpdpwssd zmm26, {x5}, dword ptr [{k} + 212]{{1to16}}\n",
"prefetcht0 [{k2} + 1248]\n",
"vmovdqa64 {x5}, zmmword ptr [{w} + 1728]\n",
"vpdpwssd zmm20, {x6}, dword ptr [{k} + 24]{{1to16}}\n",
"vpdpwssd zmm21, {x6}, dword ptr [{k} + 56]{{1to16}}\n",
"vpdpwssd zmm22, {x6}, dword ptr [{k} + 88]{{1to16}}\n",
"vpdpwssd zmm23, {x6}, dword ptr [{k} + 120]{{1to16}}\n",
"vpdpwssd zmm24, {x6}, dword ptr [{k} + 152]{{1to16}}\n",
"vpdpwssd zmm25, {x6}, dword ptr [{k} + 184]{{1to16}}\n",
"vpdpwssd zmm26, {x6}, dword ptr [{k} + 216]{{1to16}}\n",
"prefetcht0 [{k} + 1312]\n",
"vmovdqa64 zmm30, zmmword ptr [{w} + 3456]\n",
"vpdpwssd zmm20, {x7}, dword ptr [{k} + 28]{{1to16}}\n",
"vpdpwssd zmm21, {x7}, dword ptr [{k} + 60]{{1to16}}\n",
"vpdpwssd zmm22, {x7}, dword ptr [{k} + 92]{{1to16}}\n",
"vpdpwssd zmm23, {x7}, dword ptr [{k} + 124]{{1to16}}\n",
"vpdpwssd zmm24, {x7}, dword ptr [{k} + 156]{{1to16}}\n",
"vpdpwssd zmm25, {x7}, dword ptr [{k} + 188]{{1to16}}\n",
"vpdpwssd zmm26, {x7}, dword ptr [{k} + 220]{{1to16}}\n",
"prefetcht0 [{k2} + 1312]\n",
"vmovdqa64 zmm29, zmmword ptr [{w} + 5184]\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k2} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k2} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k2} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k2} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k2} + 128]{{1to16}}\n",
"vpdpwssd zmm25, {x0}, dword ptr [{k2} + 160]{{1to16}}\n",
"vpdpwssd zmm26, {x0}, dword ptr [{k2} + 192]{{1to16}}\n",
"prefetchw [{a} + 448]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k2} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k2} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k2} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k2} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k2} + 132]{{1to16}}\n",
"vpdpwssd zmm25, {x1}, dword ptr [{k2} + 164]{{1to16}}\n",
"vpdpwssd zmm26, {x1}, dword ptr [{k2} + 196]{{1to16}}\n",
"prefetchw [{a} + 512]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k2} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k2} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k2} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k2} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k2} + 136]{{1to16}}\n",
"vpdpwssd zmm25, {x2}, dword ptr [{k2} + 168]{{1to16}}\n",
"vpdpwssd zmm26, {x2}, dword ptr [{k2} + 200]{{1to16}}\n",
"prefetchw [{a} + 576]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k2} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k2} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k2} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k2} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k2} + 140]{{1to16}}\n",
"vpdpwssd zmm25, {x3}, dword ptr [{k2} + 172]{{1to16}}\n",
"vpdpwssd zmm26, {x3}, dword ptr [{k2} + 204]{{1to16}}\n",
"prefetchw [{a} + 640]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k2} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k2} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k2} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k2} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k2} + 144]{{1to16}}\n",
"vpdpwssd zmm25, {x4}, dword ptr [{k2} + 176]{{1to16}}\n",
"vpdpwssd zmm26, {x4}, dword ptr [{k2} + 208]{{1to16}}\n",
"prefetchw [{a} + 704]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k2} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k2} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k2} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k2} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k2} + 148]{{1to16}}\n",
"vpdpwssd zmm25, {x5}, dword ptr [{k2} + 180]{{1to16}}\n",
"vpdpwssd zmm26, {x5}, dword ptr [{k2} + 212]{{1to16}}\n",
"prefetchw [{a} + 768]\n",
"vpdpwssd zmm20, zmm30, dword ptr [{k2} + 24]{{1to16}}\n",
"vpdpwssd zmm21, zmm30, dword ptr [{k2} + 56]{{1to16}}\n",
"vpdpwssd zmm22, zmm30, dword ptr [{k2} + 88]{{1to16}}\n",
"vpdpwssd zmm23, zmm30, dword ptr [{k2} + 120]{{1to16}}\n",
"vpdpwssd zmm24, zmm30, dword ptr [{k2} + 152]{{1to16}}\n",
"vpdpwssd zmm25, zmm30, dword ptr [{k2} + 184]{{1to16}}\n",
"vpdpwssd zmm26, zmm30, dword ptr [{k2} + 216]{{1to16}}\n",
"prefetchw [{a} + 832]\n",
"vpdpwssd zmm20, zmm29, dword ptr [{k2} + 28]{{1to16}}\n",
"vpdpwssd zmm21, zmm29, dword ptr [{k2} + 60]{{1to16}}\n",
"vpdpwssd zmm22, zmm29, dword ptr [{k2} + 92]{{1to16}}\n",
"vpdpwssd zmm23, zmm29, dword ptr [{k2} + 124]{{1to16}}\n",
"vpdpwssd zmm24, zmm29, dword ptr [{k2} + 156]{{1to16}}\n",
"vpdpwssd zmm25, zmm29, dword ptr [{k2} + 188]{{1to16}}\n",
"vpdpwssd zmm26, zmm29, dword ptr [{k2} + 220]{{1to16}}\n",
"vpxord zmm29, zmm20, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 0], zmm29\n",
"vpxord zmm29, zmm21, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 64], zmm29\n",
"vpxord zmm29, zmm22, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 128], zmm29\n",
"vpxord zmm29, zmm23, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 192], zmm29\n",
"vpxord zmm29, zmm24, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 256], zmm29\n",
"vpxord zmm29, zmm25, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 320], zmm29\n",
"vpxord zmm29, zmm26, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 384], zmm29\n",
) };
 (reduce_first) => { concat!(
"vmovdqa64 zmm20, zmmword ptr [{a} + 0]\n",
"vpbroadcastd zmm21, dword ptr [{b} + 0]\n",
"vpbroadcastd zmm22, dword ptr [{b} + 4]\n",
"vpbroadcastd zmm23, dword ptr [{b} + 8]\n",
"vpbroadcastd zmm24, dword ptr [{b} + 12]\n",
"vpbroadcastd zmm25, dword ptr [{b} + 16]\n",
"vpbroadcastd zmm26, dword ptr [{b} + 20]\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k} + 128]{{1to16}}\n",
"vpdpwssd zmm25, {x0}, dword ptr [{k} + 160]{{1to16}}\n",
"vpdpwssd zmm26, {x0}, dword ptr [{k} + 192]{{1to16}}\n",
"prefetcht0 [{k} + 1120]\n",
"vmovdqa64 {x0}, zmmword ptr [{w} - 6912]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k} + 132]{{1to16}}\n",
"vpdpwssd zmm25, {x1}, dword ptr [{k} + 164]{{1to16}}\n",
"vpdpwssd zmm26, {x1}, dword ptr [{k} + 196]{{1to16}}\n",
"prefetcht0 [{k2} + 1120]\n",
"vmovdqa64 {x1}, zmmword ptr [{w} - 5184]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k} + 136]{{1to16}}\n",
"vpdpwssd zmm25, {x2}, dword ptr [{k} + 168]{{1to16}}\n",
"vpdpwssd zmm26, {x2}, dword ptr [{k} + 200]{{1to16}}\n",
"prefetcht0 [{k} + 1184]\n",
"vmovdqa64 {x2}, zmmword ptr [{w} - 3456]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k} + 140]{{1to16}}\n",
"vpdpwssd zmm25, {x3}, dword ptr [{k} + 172]{{1to16}}\n",
"vpdpwssd zmm26, {x3}, dword ptr [{k} + 204]{{1to16}}\n",
"prefetcht0 [{k2} + 1184]\n",
"vmovdqa64 {x3}, zmmword ptr [{w} - 1728]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k} + 144]{{1to16}}\n",
"vpdpwssd zmm25, {x4}, dword ptr [{k} + 176]{{1to16}}\n",
"vpdpwssd zmm26, {x4}, dword ptr [{k} + 208]{{1to16}}\n",
"prefetcht0 [{k} + 1248]\n",
"vmovdqa64 {x4}, zmmword ptr [{w}]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k} + 148]{{1to16}}\n",
"vpdpwssd zmm25, {x5}, dword ptr [{k} + 180]{{1to16}}\n",
"vpdpwssd zmm26, {x5}, dword ptr [{k} + 212]{{1to16}}\n",
"prefetcht0 [{k2} + 1248]\n",
"vmovdqa64 {x5}, zmmword ptr [{w} + 1728]\n",
"vpdpwssd zmm20, {x6}, dword ptr [{k} + 24]{{1to16}}\n",
"vpdpwssd zmm21, {x6}, dword ptr [{k} + 56]{{1to16}}\n",
"vpdpwssd zmm22, {x6}, dword ptr [{k} + 88]{{1to16}}\n",
"vpdpwssd zmm23, {x6}, dword ptr [{k} + 120]{{1to16}}\n",
"vpdpwssd zmm24, {x6}, dword ptr [{k} + 152]{{1to16}}\n",
"vpdpwssd zmm25, {x6}, dword ptr [{k} + 184]{{1to16}}\n",
"vpdpwssd zmm26, {x6}, dword ptr [{k} + 216]{{1to16}}\n",
"prefetcht0 [{k} + 1312]\n",
"vmovdqa64 zmm30, zmmword ptr [{w} + 3456]\n",
"vpdpwssd zmm20, {x7}, dword ptr [{k} + 28]{{1to16}}\n",
"vpdpwssd zmm21, {x7}, dword ptr [{k} + 60]{{1to16}}\n",
"vpdpwssd zmm22, {x7}, dword ptr [{k} + 92]{{1to16}}\n",
"vpdpwssd zmm23, {x7}, dword ptr [{k} + 124]{{1to16}}\n",
"vpdpwssd zmm24, {x7}, dword ptr [{k} + 156]{{1to16}}\n",
"vpdpwssd zmm25, {x7}, dword ptr [{k} + 188]{{1to16}}\n",
"vpdpwssd zmm26, {x7}, dword ptr [{k} + 220]{{1to16}}\n",
"prefetcht0 [{k2} + 1312]\n",
"vmovdqa64 zmm29, zmmword ptr [{w} + 5184]\n",
"add {w}, 13824\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k2} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k2} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k2} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k2} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k2} + 128]{{1to16}}\n",
"vpdpwssd zmm25, {x0}, dword ptr [{k2} + 160]{{1to16}}\n",
"vpdpwssd zmm26, {x0}, dword ptr [{k2} + 192]{{1to16}}\n",
"vmovdqa64 {x0}, zmmword ptr [{w} - 6912]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k2} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k2} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k2} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k2} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k2} + 132]{{1to16}}\n",
"vpdpwssd zmm25, {x1}, dword ptr [{k2} + 164]{{1to16}}\n",
"vpdpwssd zmm26, {x1}, dword ptr [{k2} + 196]{{1to16}}\n",
"vmovdqa64 {x1}, zmmword ptr [{w} - 5184]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k2} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k2} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k2} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k2} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k2} + 136]{{1to16}}\n",
"vpdpwssd zmm25, {x2}, dword ptr [{k2} + 168]{{1to16}}\n",
"vpdpwssd zmm26, {x2}, dword ptr [{k2} + 200]{{1to16}}\n",
"vmovdqa64 {x2}, zmmword ptr [{w} - 3456]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k2} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k2} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k2} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k2} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k2} + 140]{{1to16}}\n",
"vpdpwssd zmm25, {x3}, dword ptr [{k2} + 172]{{1to16}}\n",
"vpdpwssd zmm26, {x3}, dword ptr [{k2} + 204]{{1to16}}\n",
"vmovdqa64 {x3}, zmmword ptr [{w} - 1728]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k2} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k2} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k2} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k2} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k2} + 144]{{1to16}}\n",
"vpdpwssd zmm25, {x4}, dword ptr [{k2} + 176]{{1to16}}\n",
"vpdpwssd zmm26, {x4}, dword ptr [{k2} + 208]{{1to16}}\n",
"vmovdqa64 {x4}, zmmword ptr [{w}]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k2} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k2} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k2} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k2} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k2} + 148]{{1to16}}\n",
"vpdpwssd zmm25, {x5}, dword ptr [{k2} + 180]{{1to16}}\n",
"vpdpwssd zmm26, {x5}, dword ptr [{k2} + 212]{{1to16}}\n",
"vmovdqa64 {x5}, zmmword ptr [{w} + 1728]\n",
"vpdpwssd zmm20, zmm30, dword ptr [{k2} + 24]{{1to16}}\n",
"vpdpwssd zmm21, zmm30, dword ptr [{k2} + 56]{{1to16}}\n",
"vpdpwssd zmm22, zmm30, dword ptr [{k2} + 88]{{1to16}}\n",
"vpdpwssd zmm23, zmm30, dword ptr [{k2} + 120]{{1to16}}\n",
"vpdpwssd zmm24, zmm30, dword ptr [{k2} + 152]{{1to16}}\n",
"vpdpwssd zmm25, zmm30, dword ptr [{k2} + 184]{{1to16}}\n",
"vpdpwssd zmm26, zmm30, dword ptr [{k2} + 216]{{1to16}}\n",
"vmovdqa64 {x6}, zmmword ptr [{w} + 3456]\n",
"vpdpwssd zmm20, zmm29, dword ptr [{k2} + 28]{{1to16}}\n",
"vpdpwssd zmm21, zmm29, dword ptr [{k2} + 60]{{1to16}}\n",
"vpdpwssd zmm22, zmm29, dword ptr [{k2} + 92]{{1to16}}\n",
"vpdpwssd zmm23, zmm29, dword ptr [{k2} + 124]{{1to16}}\n",
"vpdpwssd zmm24, zmm29, dword ptr [{k2} + 156]{{1to16}}\n",
"vpdpwssd zmm25, zmm29, dword ptr [{k2} + 188]{{1to16}}\n",
"vpdpwssd zmm26, zmm29, dword ptr [{k2} + 220]{{1to16}}\n",
"vmovdqa64 {x7}, zmmword ptr [{w} + 5184]\n",
"add {k}, 290304\n",
"add {k2}, 290304\n",
"add {w}, 13824\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k} + 128]{{1to16}}\n",
"vpdpwssd zmm25, {x0}, dword ptr [{k} + 160]{{1to16}}\n",
"vpdpwssd zmm26, {x0}, dword ptr [{k} + 192]{{1to16}}\n",
"prefetcht0 [{k} + 1120]\n",
"vmovdqa64 {x0}, zmmword ptr [{w} - 6912]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k} + 132]{{1to16}}\n",
"vpdpwssd zmm25, {x1}, dword ptr [{k} + 164]{{1to16}}\n",
"vpdpwssd zmm26, {x1}, dword ptr [{k} + 196]{{1to16}}\n",
"prefetcht0 [{k2} + 1120]\n",
"vmovdqa64 {x1}, zmmword ptr [{w} - 5184]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k} + 136]{{1to16}}\n",
"vpdpwssd zmm25, {x2}, dword ptr [{k} + 168]{{1to16}}\n",
"vpdpwssd zmm26, {x2}, dword ptr [{k} + 200]{{1to16}}\n",
"prefetcht0 [{k} + 1184]\n",
"vmovdqa64 {x2}, zmmword ptr [{w} - 3456]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k} + 140]{{1to16}}\n",
"vpdpwssd zmm25, {x3}, dword ptr [{k} + 172]{{1to16}}\n",
"vpdpwssd zmm26, {x3}, dword ptr [{k} + 204]{{1to16}}\n",
"prefetcht0 [{k2} + 1184]\n",
"vmovdqa64 {x3}, zmmword ptr [{w} - 1728]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k} + 144]{{1to16}}\n",
"vpdpwssd zmm25, {x4}, dword ptr [{k} + 176]{{1to16}}\n",
"vpdpwssd zmm26, {x4}, dword ptr [{k} + 208]{{1to16}}\n",
"prefetcht0 [{k} + 1248]\n",
"vmovdqa64 {x4}, zmmword ptr [{w}]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k} + 148]{{1to16}}\n",
"vpdpwssd zmm25, {x5}, dword ptr [{k} + 180]{{1to16}}\n",
"vpdpwssd zmm26, {x5}, dword ptr [{k} + 212]{{1to16}}\n",
"prefetcht0 [{k2} + 1248]\n",
"vmovdqa64 {x5}, zmmword ptr [{w} + 1728]\n",
"vpdpwssd zmm20, {x6}, dword ptr [{k} + 24]{{1to16}}\n",
"vpdpwssd zmm21, {x6}, dword ptr [{k} + 56]{{1to16}}\n",
"vpdpwssd zmm22, {x6}, dword ptr [{k} + 88]{{1to16}}\n",
"vpdpwssd zmm23, {x6}, dword ptr [{k} + 120]{{1to16}}\n",
"vpdpwssd zmm24, {x6}, dword ptr [{k} + 152]{{1to16}}\n",
"vpdpwssd zmm25, {x6}, dword ptr [{k} + 184]{{1to16}}\n",
"vpdpwssd zmm26, {x6}, dword ptr [{k} + 216]{{1to16}}\n",
"prefetcht0 [{k} + 1312]\n",
"vmovdqa64 zmm30, zmmword ptr [{w} + 3456]\n",
"vpdpwssd zmm20, {x7}, dword ptr [{k} + 28]{{1to16}}\n",
"vpdpwssd zmm21, {x7}, dword ptr [{k} + 60]{{1to16}}\n",
"vpdpwssd zmm22, {x7}, dword ptr [{k} + 92]{{1to16}}\n",
"vpdpwssd zmm23, {x7}, dword ptr [{k} + 124]{{1to16}}\n",
"vpdpwssd zmm24, {x7}, dword ptr [{k} + 156]{{1to16}}\n",
"vpdpwssd zmm25, {x7}, dword ptr [{k} + 188]{{1to16}}\n",
"vpdpwssd zmm26, {x7}, dword ptr [{k} + 220]{{1to16}}\n",
"prefetcht0 [{k2} + 1312]\n",
"vmovdqa64 zmm29, zmmword ptr [{w} + 5184]\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k2} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k2} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k2} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k2} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k2} + 128]{{1to16}}\n",
"vpdpwssd zmm25, {x0}, dword ptr [{k2} + 160]{{1to16}}\n",
"vpdpwssd zmm26, {x0}, dword ptr [{k2} + 192]{{1to16}}\n",
"prefetchw [{a} + 448]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k2} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k2} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k2} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k2} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k2} + 132]{{1to16}}\n",
"vpdpwssd zmm25, {x1}, dword ptr [{k2} + 164]{{1to16}}\n",
"vpdpwssd zmm26, {x1}, dword ptr [{k2} + 196]{{1to16}}\n",
"prefetchw [{a} + 512]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k2} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k2} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k2} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k2} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k2} + 136]{{1to16}}\n",
"vpdpwssd zmm25, {x2}, dword ptr [{k2} + 168]{{1to16}}\n",
"vpdpwssd zmm26, {x2}, dword ptr [{k2} + 200]{{1to16}}\n",
"prefetchw [{a} + 576]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k2} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k2} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k2} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k2} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k2} + 140]{{1to16}}\n",
"vpdpwssd zmm25, {x3}, dword ptr [{k2} + 172]{{1to16}}\n",
"vpdpwssd zmm26, {x3}, dword ptr [{k2} + 204]{{1to16}}\n",
"prefetchw [{a} + 640]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k2} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k2} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k2} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k2} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k2} + 144]{{1to16}}\n",
"vpdpwssd zmm25, {x4}, dword ptr [{k2} + 176]{{1to16}}\n",
"vpdpwssd zmm26, {x4}, dword ptr [{k2} + 208]{{1to16}}\n",
"prefetchw [{a} + 704]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k2} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k2} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k2} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k2} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k2} + 148]{{1to16}}\n",
"vpdpwssd zmm25, {x5}, dword ptr [{k2} + 180]{{1to16}}\n",
"vpdpwssd zmm26, {x5}, dword ptr [{k2} + 212]{{1to16}}\n",
"prefetchw [{a} + 768]\n",
"vpdpwssd zmm20, zmm30, dword ptr [{k2} + 24]{{1to16}}\n",
"vpdpwssd zmm21, zmm30, dword ptr [{k2} + 56]{{1to16}}\n",
"vpdpwssd zmm22, zmm30, dword ptr [{k2} + 88]{{1to16}}\n",
"vpdpwssd zmm23, zmm30, dword ptr [{k2} + 120]{{1to16}}\n",
"vpdpwssd zmm24, zmm30, dword ptr [{k2} + 152]{{1to16}}\n",
"vpdpwssd zmm25, zmm30, dword ptr [{k2} + 184]{{1to16}}\n",
"vpdpwssd zmm26, zmm30, dword ptr [{k2} + 216]{{1to16}}\n",
"prefetchw [{a} + 832]\n",
"vpdpwssd zmm20, zmm29, dword ptr [{k2} + 28]{{1to16}}\n",
"vpdpwssd zmm21, zmm29, dword ptr [{k2} + 60]{{1to16}}\n",
"vpdpwssd zmm22, zmm29, dword ptr [{k2} + 92]{{1to16}}\n",
"vpdpwssd zmm23, zmm29, dword ptr [{k2} + 124]{{1to16}}\n",
"vpdpwssd zmm24, zmm29, dword ptr [{k2} + 156]{{1to16}}\n",
"vpdpwssd zmm25, zmm29, dword ptr [{k2} + 188]{{1to16}}\n",
"vpdpwssd zmm26, zmm29, dword ptr [{k2} + 220]{{1to16}}\n",
"vpxord zmm29, zmm20, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 0], zmm29\n",
"vpxord zmm29, zmm21, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 64], zmm29\n",
"vpxord zmm29, zmm22, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 128], zmm29\n",
"vpxord zmm29, zmm23, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 192], zmm29\n",
"vpxord zmm29, zmm24, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 256], zmm29\n",
"vpxord zmm29, zmm25, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 320], zmm29\n",
"vpxord zmm29, zmm26, zmm28\n",
"vpmaddwd zmm29, zmm29, zmm27\n",
"vmovdqa64 zmmword ptr [{a} + 384], zmm29\n",
) };
 (plain_first) => { concat!(
"vmovdqa64 zmm20, zmmword ptr [{a} + 0]\n",
"vpbroadcastd zmm21, dword ptr [{b} + 0]\n",
"vpbroadcastd zmm22, dword ptr [{b} + 4]\n",
"vpbroadcastd zmm23, dword ptr [{b} + 8]\n",
"vpbroadcastd zmm24, dword ptr [{b} + 12]\n",
"vpbroadcastd zmm25, dword ptr [{b} + 16]\n",
"vpbroadcastd zmm26, dword ptr [{b} + 20]\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k} + 128]{{1to16}}\n",
"vpdpwssd zmm25, {x0}, dword ptr [{k} + 160]{{1to16}}\n",
"vpdpwssd zmm26, {x0}, dword ptr [{k} + 192]{{1to16}}\n",
"prefetcht0 [{k} + 1120]\n",
"vmovdqa64 {x0}, zmmword ptr [{w} - 6912]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k} + 132]{{1to16}}\n",
"vpdpwssd zmm25, {x1}, dword ptr [{k} + 164]{{1to16}}\n",
"vpdpwssd zmm26, {x1}, dword ptr [{k} + 196]{{1to16}}\n",
"prefetcht0 [{k2} + 1120]\n",
"vmovdqa64 {x1}, zmmword ptr [{w} - 5184]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k} + 136]{{1to16}}\n",
"vpdpwssd zmm25, {x2}, dword ptr [{k} + 168]{{1to16}}\n",
"vpdpwssd zmm26, {x2}, dword ptr [{k} + 200]{{1to16}}\n",
"prefetcht0 [{k} + 1184]\n",
"vmovdqa64 {x2}, zmmword ptr [{w} - 3456]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k} + 140]{{1to16}}\n",
"vpdpwssd zmm25, {x3}, dword ptr [{k} + 172]{{1to16}}\n",
"vpdpwssd zmm26, {x3}, dword ptr [{k} + 204]{{1to16}}\n",
"prefetcht0 [{k2} + 1184]\n",
"vmovdqa64 {x3}, zmmword ptr [{w} - 1728]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k} + 144]{{1to16}}\n",
"vpdpwssd zmm25, {x4}, dword ptr [{k} + 176]{{1to16}}\n",
"vpdpwssd zmm26, {x4}, dword ptr [{k} + 208]{{1to16}}\n",
"prefetcht0 [{k} + 1248]\n",
"vmovdqa64 {x4}, zmmword ptr [{w}]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k} + 148]{{1to16}}\n",
"vpdpwssd zmm25, {x5}, dword ptr [{k} + 180]{{1to16}}\n",
"vpdpwssd zmm26, {x5}, dword ptr [{k} + 212]{{1to16}}\n",
"prefetcht0 [{k2} + 1248]\n",
"vmovdqa64 {x5}, zmmword ptr [{w} + 1728]\n",
"vpdpwssd zmm20, {x6}, dword ptr [{k} + 24]{{1to16}}\n",
"vpdpwssd zmm21, {x6}, dword ptr [{k} + 56]{{1to16}}\n",
"vpdpwssd zmm22, {x6}, dword ptr [{k} + 88]{{1to16}}\n",
"vpdpwssd zmm23, {x6}, dword ptr [{k} + 120]{{1to16}}\n",
"vpdpwssd zmm24, {x6}, dword ptr [{k} + 152]{{1to16}}\n",
"vpdpwssd zmm25, {x6}, dword ptr [{k} + 184]{{1to16}}\n",
"vpdpwssd zmm26, {x6}, dword ptr [{k} + 216]{{1to16}}\n",
"prefetcht0 [{k} + 1312]\n",
"vmovdqa64 zmm30, zmmword ptr [{w} + 3456]\n",
"vpdpwssd zmm20, {x7}, dword ptr [{k} + 28]{{1to16}}\n",
"vpdpwssd zmm21, {x7}, dword ptr [{k} + 60]{{1to16}}\n",
"vpdpwssd zmm22, {x7}, dword ptr [{k} + 92]{{1to16}}\n",
"vpdpwssd zmm23, {x7}, dword ptr [{k} + 124]{{1to16}}\n",
"vpdpwssd zmm24, {x7}, dword ptr [{k} + 156]{{1to16}}\n",
"vpdpwssd zmm25, {x7}, dword ptr [{k} + 188]{{1to16}}\n",
"vpdpwssd zmm26, {x7}, dword ptr [{k} + 220]{{1to16}}\n",
"prefetcht0 [{k2} + 1312]\n",
"vmovdqa64 zmm29, zmmword ptr [{w} + 5184]\n",
"add {w}, 13824\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k2} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k2} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k2} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k2} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k2} + 128]{{1to16}}\n",
"vpdpwssd zmm25, {x0}, dword ptr [{k2} + 160]{{1to16}}\n",
"vpdpwssd zmm26, {x0}, dword ptr [{k2} + 192]{{1to16}}\n",
"vmovdqa64 {x0}, zmmword ptr [{w} - 6912]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k2} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k2} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k2} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k2} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k2} + 132]{{1to16}}\n",
"vpdpwssd zmm25, {x1}, dword ptr [{k2} + 164]{{1to16}}\n",
"vpdpwssd zmm26, {x1}, dword ptr [{k2} + 196]{{1to16}}\n",
"vmovdqa64 {x1}, zmmword ptr [{w} - 5184]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k2} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k2} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k2} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k2} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k2} + 136]{{1to16}}\n",
"vpdpwssd zmm25, {x2}, dword ptr [{k2} + 168]{{1to16}}\n",
"vpdpwssd zmm26, {x2}, dword ptr [{k2} + 200]{{1to16}}\n",
"vmovdqa64 {x2}, zmmword ptr [{w} - 3456]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k2} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k2} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k2} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k2} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k2} + 140]{{1to16}}\n",
"vpdpwssd zmm25, {x3}, dword ptr [{k2} + 172]{{1to16}}\n",
"vpdpwssd zmm26, {x3}, dword ptr [{k2} + 204]{{1to16}}\n",
"vmovdqa64 {x3}, zmmword ptr [{w} - 1728]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k2} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k2} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k2} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k2} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k2} + 144]{{1to16}}\n",
"vpdpwssd zmm25, {x4}, dword ptr [{k2} + 176]{{1to16}}\n",
"vpdpwssd zmm26, {x4}, dword ptr [{k2} + 208]{{1to16}}\n",
"vmovdqa64 {x4}, zmmword ptr [{w}]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k2} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k2} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k2} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k2} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k2} + 148]{{1to16}}\n",
"vpdpwssd zmm25, {x5}, dword ptr [{k2} + 180]{{1to16}}\n",
"vpdpwssd zmm26, {x5}, dword ptr [{k2} + 212]{{1to16}}\n",
"vmovdqa64 {x5}, zmmword ptr [{w} + 1728]\n",
"vpdpwssd zmm20, zmm30, dword ptr [{k2} + 24]{{1to16}}\n",
"vpdpwssd zmm21, zmm30, dword ptr [{k2} + 56]{{1to16}}\n",
"vpdpwssd zmm22, zmm30, dword ptr [{k2} + 88]{{1to16}}\n",
"vpdpwssd zmm23, zmm30, dword ptr [{k2} + 120]{{1to16}}\n",
"vpdpwssd zmm24, zmm30, dword ptr [{k2} + 152]{{1to16}}\n",
"vpdpwssd zmm25, zmm30, dword ptr [{k2} + 184]{{1to16}}\n",
"vpdpwssd zmm26, zmm30, dword ptr [{k2} + 216]{{1to16}}\n",
"vmovdqa64 {x6}, zmmword ptr [{w} + 3456]\n",
"vpdpwssd zmm20, zmm29, dword ptr [{k2} + 28]{{1to16}}\n",
"vpdpwssd zmm21, zmm29, dword ptr [{k2} + 60]{{1to16}}\n",
"vpdpwssd zmm22, zmm29, dword ptr [{k2} + 92]{{1to16}}\n",
"vpdpwssd zmm23, zmm29, dword ptr [{k2} + 124]{{1to16}}\n",
"vpdpwssd zmm24, zmm29, dword ptr [{k2} + 156]{{1to16}}\n",
"vpdpwssd zmm25, zmm29, dword ptr [{k2} + 188]{{1to16}}\n",
"vpdpwssd zmm26, zmm29, dword ptr [{k2} + 220]{{1to16}}\n",
"vmovdqa64 {x7}, zmmword ptr [{w} + 5184]\n",
"add {k}, 290304\n",
"add {k2}, 290304\n",
"add {w}, 13824\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k} + 128]{{1to16}}\n",
"vpdpwssd zmm25, {x0}, dword ptr [{k} + 160]{{1to16}}\n",
"vpdpwssd zmm26, {x0}, dword ptr [{k} + 192]{{1to16}}\n",
"prefetcht0 [{k} + 1120]\n",
"vmovdqa64 {x0}, zmmword ptr [{w} - 6912]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k} + 132]{{1to16}}\n",
"vpdpwssd zmm25, {x1}, dword ptr [{k} + 164]{{1to16}}\n",
"vpdpwssd zmm26, {x1}, dword ptr [{k} + 196]{{1to16}}\n",
"prefetcht0 [{k2} + 1120]\n",
"vmovdqa64 {x1}, zmmword ptr [{w} - 5184]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k} + 136]{{1to16}}\n",
"vpdpwssd zmm25, {x2}, dword ptr [{k} + 168]{{1to16}}\n",
"vpdpwssd zmm26, {x2}, dword ptr [{k} + 200]{{1to16}}\n",
"prefetcht0 [{k} + 1184]\n",
"vmovdqa64 {x2}, zmmword ptr [{w} - 3456]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k} + 140]{{1to16}}\n",
"vpdpwssd zmm25, {x3}, dword ptr [{k} + 172]{{1to16}}\n",
"vpdpwssd zmm26, {x3}, dword ptr [{k} + 204]{{1to16}}\n",
"prefetcht0 [{k2} + 1184]\n",
"vmovdqa64 {x3}, zmmword ptr [{w} - 1728]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k} + 144]{{1to16}}\n",
"vpdpwssd zmm25, {x4}, dword ptr [{k} + 176]{{1to16}}\n",
"vpdpwssd zmm26, {x4}, dword ptr [{k} + 208]{{1to16}}\n",
"prefetcht0 [{k} + 1248]\n",
"vmovdqa64 {x4}, zmmword ptr [{w}]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k} + 148]{{1to16}}\n",
"vpdpwssd zmm25, {x5}, dword ptr [{k} + 180]{{1to16}}\n",
"vpdpwssd zmm26, {x5}, dword ptr [{k} + 212]{{1to16}}\n",
"prefetcht0 [{k2} + 1248]\n",
"vmovdqa64 {x5}, zmmword ptr [{w} + 1728]\n",
"vpdpwssd zmm20, {x6}, dword ptr [{k} + 24]{{1to16}}\n",
"vpdpwssd zmm21, {x6}, dword ptr [{k} + 56]{{1to16}}\n",
"vpdpwssd zmm22, {x6}, dword ptr [{k} + 88]{{1to16}}\n",
"vpdpwssd zmm23, {x6}, dword ptr [{k} + 120]{{1to16}}\n",
"vpdpwssd zmm24, {x6}, dword ptr [{k} + 152]{{1to16}}\n",
"vpdpwssd zmm25, {x6}, dword ptr [{k} + 184]{{1to16}}\n",
"vpdpwssd zmm26, {x6}, dword ptr [{k} + 216]{{1to16}}\n",
"prefetcht0 [{k} + 1312]\n",
"vmovdqa64 zmm30, zmmword ptr [{w} + 3456]\n",
"vpdpwssd zmm20, {x7}, dword ptr [{k} + 28]{{1to16}}\n",
"vpdpwssd zmm21, {x7}, dword ptr [{k} + 60]{{1to16}}\n",
"vpdpwssd zmm22, {x7}, dword ptr [{k} + 92]{{1to16}}\n",
"vpdpwssd zmm23, {x7}, dword ptr [{k} + 124]{{1to16}}\n",
"vpdpwssd zmm24, {x7}, dword ptr [{k} + 156]{{1to16}}\n",
"vpdpwssd zmm25, {x7}, dword ptr [{k} + 188]{{1to16}}\n",
"vpdpwssd zmm26, {x7}, dword ptr [{k} + 220]{{1to16}}\n",
"prefetcht0 [{k2} + 1312]\n",
"vmovdqa64 zmm29, zmmword ptr [{w} + 5184]\n",
"vpdpwssd zmm20, {x0}, dword ptr [{k2} + 0]{{1to16}}\n",
"vpdpwssd zmm21, {x0}, dword ptr [{k2} + 32]{{1to16}}\n",
"vpdpwssd zmm22, {x0}, dword ptr [{k2} + 64]{{1to16}}\n",
"vpdpwssd zmm23, {x0}, dword ptr [{k2} + 96]{{1to16}}\n",
"vpdpwssd zmm24, {x0}, dword ptr [{k2} + 128]{{1to16}}\n",
"vpdpwssd zmm25, {x0}, dword ptr [{k2} + 160]{{1to16}}\n",
"vpdpwssd zmm26, {x0}, dword ptr [{k2} + 192]{{1to16}}\n",
"prefetchw [{a} + 448]\n",
"vpdpwssd zmm20, {x1}, dword ptr [{k2} + 4]{{1to16}}\n",
"vpdpwssd zmm21, {x1}, dword ptr [{k2} + 36]{{1to16}}\n",
"vpdpwssd zmm22, {x1}, dword ptr [{k2} + 68]{{1to16}}\n",
"vpdpwssd zmm23, {x1}, dword ptr [{k2} + 100]{{1to16}}\n",
"vpdpwssd zmm24, {x1}, dword ptr [{k2} + 132]{{1to16}}\n",
"vpdpwssd zmm25, {x1}, dword ptr [{k2} + 164]{{1to16}}\n",
"vpdpwssd zmm26, {x1}, dword ptr [{k2} + 196]{{1to16}}\n",
"prefetchw [{a} + 512]\n",
"vpdpwssd zmm20, {x2}, dword ptr [{k2} + 8]{{1to16}}\n",
"vpdpwssd zmm21, {x2}, dword ptr [{k2} + 40]{{1to16}}\n",
"vpdpwssd zmm22, {x2}, dword ptr [{k2} + 72]{{1to16}}\n",
"vpdpwssd zmm23, {x2}, dword ptr [{k2} + 104]{{1to16}}\n",
"vpdpwssd zmm24, {x2}, dword ptr [{k2} + 136]{{1to16}}\n",
"vpdpwssd zmm25, {x2}, dword ptr [{k2} + 168]{{1to16}}\n",
"vpdpwssd zmm26, {x2}, dword ptr [{k2} + 200]{{1to16}}\n",
"prefetchw [{a} + 576]\n",
"vpdpwssd zmm20, {x3}, dword ptr [{k2} + 12]{{1to16}}\n",
"vpdpwssd zmm21, {x3}, dword ptr [{k2} + 44]{{1to16}}\n",
"vpdpwssd zmm22, {x3}, dword ptr [{k2} + 76]{{1to16}}\n",
"vpdpwssd zmm23, {x3}, dword ptr [{k2} + 108]{{1to16}}\n",
"vpdpwssd zmm24, {x3}, dword ptr [{k2} + 140]{{1to16}}\n",
"vpdpwssd zmm25, {x3}, dword ptr [{k2} + 172]{{1to16}}\n",
"vpdpwssd zmm26, {x3}, dword ptr [{k2} + 204]{{1to16}}\n",
"prefetchw [{a} + 640]\n",
"vpdpwssd zmm20, {x4}, dword ptr [{k2} + 16]{{1to16}}\n",
"vpdpwssd zmm21, {x4}, dword ptr [{k2} + 48]{{1to16}}\n",
"vpdpwssd zmm22, {x4}, dword ptr [{k2} + 80]{{1to16}}\n",
"vpdpwssd zmm23, {x4}, dword ptr [{k2} + 112]{{1to16}}\n",
"vpdpwssd zmm24, {x4}, dword ptr [{k2} + 144]{{1to16}}\n",
"vpdpwssd zmm25, {x4}, dword ptr [{k2} + 176]{{1to16}}\n",
"vpdpwssd zmm26, {x4}, dword ptr [{k2} + 208]{{1to16}}\n",
"prefetchw [{a} + 704]\n",
"vpdpwssd zmm20, {x5}, dword ptr [{k2} + 20]{{1to16}}\n",
"vpdpwssd zmm21, {x5}, dword ptr [{k2} + 52]{{1to16}}\n",
"vpdpwssd zmm22, {x5}, dword ptr [{k2} + 84]{{1to16}}\n",
"vpdpwssd zmm23, {x5}, dword ptr [{k2} + 116]{{1to16}}\n",
"vpdpwssd zmm24, {x5}, dword ptr [{k2} + 148]{{1to16}}\n",
"vpdpwssd zmm25, {x5}, dword ptr [{k2} + 180]{{1to16}}\n",
"vpdpwssd zmm26, {x5}, dword ptr [{k2} + 212]{{1to16}}\n",
"prefetchw [{a} + 768]\n",
"vpdpwssd zmm20, zmm30, dword ptr [{k2} + 24]{{1to16}}\n",
"vpdpwssd zmm21, zmm30, dword ptr [{k2} + 56]{{1to16}}\n",
"vpdpwssd zmm22, zmm30, dword ptr [{k2} + 88]{{1to16}}\n",
"vpdpwssd zmm23, zmm30, dword ptr [{k2} + 120]{{1to16}}\n",
"vpdpwssd zmm24, zmm30, dword ptr [{k2} + 152]{{1to16}}\n",
"vpdpwssd zmm25, zmm30, dword ptr [{k2} + 184]{{1to16}}\n",
"vpdpwssd zmm26, zmm30, dword ptr [{k2} + 216]{{1to16}}\n",
"prefetchw [{a} + 832]\n",
"vpdpwssd zmm20, zmm29, dword ptr [{k2} + 28]{{1to16}}\n",
"vpdpwssd zmm21, zmm29, dword ptr [{k2} + 60]{{1to16}}\n",
"vpdpwssd zmm22, zmm29, dword ptr [{k2} + 92]{{1to16}}\n",
"vpdpwssd zmm23, zmm29, dword ptr [{k2} + 124]{{1to16}}\n",
"vpdpwssd zmm24, zmm29, dword ptr [{k2} + 156]{{1to16}}\n",
"vpdpwssd zmm25, zmm29, dword ptr [{k2} + 188]{{1to16}}\n",
"vpdpwssd zmm26, zmm29, dword ptr [{k2} + 220]{{1to16}}\n",
"vmovdqa64 zmmword ptr [{a} + 0], zmm20\n",
"vmovdqa64 zmmword ptr [{a} + 64], zmm21\n",
"vmovdqa64 zmmword ptr [{a} + 128], zmm22\n",
"vmovdqa64 zmmword ptr [{a} + 192], zmm23\n",
"vmovdqa64 zmmword ptr [{a} + 256], zmm24\n",
"vmovdqa64 zmmword ptr [{a} + 320], zmm25\n",
"vmovdqa64 zmmword ptr [{a} + 384], zmm26\n",
) };
}

pub struct SyntheticKey<const S: usize> {
    pub pairs: Vec<u32>,
    pub mur: Vec<i32>,
    pub mu: [u32; N],
    pub elements: usize,
}

fn folds_in_chunk_cp(np: usize, cp: usize, fp: usize, c: usize) -> usize {
    let hl = np / 2;
    let cph = hl.div_ceil(cp);
    let (h, l) = (c / cph, c % cph);
    let start = h * hl + l * cp;
    let end = (start + cp).min((h + 1) * hl);
    (end - start).div_ceil(fp)
}

fn chunk_at_cp(np: usize, cp: usize, b: usize) -> usize {
    let hl = np / 2;
    let cph = hl.div_ceil(cp);
    (b / hl) * cph + (b % hl).div_ceil(cp)
}

fn folds_in_range_cp(np: usize, cp: usize, fp: usize, r: core::ops::Range<usize>) -> usize {
    (chunk_at_cp(np, cp, r.start)..chunk_at_cp(np, cp, r.end))
        .map(|c| folds_in_chunk_cp(np, cp, fp, c))
        .sum()
}

impl<const S: usize> SyntheticKey<S> {
    pub fn build(elements: usize, chunk_pairs: usize, fold_pairs: usize) -> Self {
        let np = elements / 2;
        let lock_words = N * S * LOCK;
        let n_words = (np / LOCK) * lock_words;
        let mut pairs = vec![0u32; n_words];
        let mut st = 0x51a7_9721_1234_5678u64 ^ (S as u64);
        for w in &mut pairs {
            st ^= st << 13;
            st ^= st >> 7;
            st ^= st << 17;
            let lo = ((st as u32 % 9721) as i32 - 4860) as i16 as u16 as u32;
            let hi = (((st >> 16) as u32 % 9721) as i32 - 4860) as i16 as u16 as u32;
            *w = lo | (hi << 16);
        }
        let cph = (np / 2).div_ceil(chunk_pairs);
        let chunks = 2 * cph;
        let mut mur = vec![0i32; chunks * N * (S - 1)];
        for c in 0..chunks {
            let fb = fold_bias(folds_in_chunk_cp(np, chunk_pairs, fold_pairs, c));
            for slot in 0..N {
                for d in 0..(S - 1) {
                    mur[(c * N + slot) * (S - 1) + d] = fb;
                }
            }
        }
        let mu = [0u32; N];
        SyntheticKey { pairs, mur, mu, elements }
    }
}

#[repr(C, align(64))]
struct SAccN<const S: usize> {
    v: [[[i32; 16]; S]; N],
}

struct SmsWorkerN<const S: usize> {
    acc: Box<[SAccN<S>]>,
    pend: Box<[Batch32]>,
    total: Box<[Total]>,
    idx: Box<[crate::simd::transpose_f162::SmsR3PairIndex32]>,
    w: Box<[Blk27]>,
}

impl<const S: usize> SmsWorkerN<S> {
    fn new(wide32: bool) -> Self {
        SmsWorkerN {
            acc: zeroed_slice(1),
            pend: zeroed_slice(1),
            total: zeroed_slice(1),
            idx: zeroed_slice(if wide32 { 34 } else { 19 }),
            w: zeroed_slice(if wide32 { 6 * 32 + 2 } else { 6 * 16 + 2 }),
        }
    }
}

#[target_feature(enable = "avx512f")]
unsafe fn fill_stream_n<const S: usize>(a: &mut SAccN<S>, s: usize, v: i32) {
    let p = (a.v.as_mut_ptr() as *mut __m512i).add(s);
    let x = _mm512_set1_epi32(v);
    for j in 0..N {
        _mm512_store_si512(p.add(S * j), x);
    }
}

struct WideSinkDynN<const H: usize> {
    k: *const u32,
    acc: *mut i32,
    b: *const i32,
    f: unsafe fn(*const u32, *mut i32, *const i32, usize, *const i16, usize, usize),
}
impl<const H: usize> vb::SliceSink<H> for WideSinkDynN<H> {
    #[inline(always)]
    unsafe fn rows(&mut self, blk: usize, w: [*const i16; H], r0: usize, r1: usize) {
        (self.f)(self.k, self.acc, self.b, blk, w[0], r0, r1);
    }
}

#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vnni")]
unsafe fn wide_sink_rows_5<const RED: bool, const FIRST: bool>(
    kp: *const u32,
    accp: *mut i32,
    bias: *const i32,
    blk: usize,
    w0: *const i16,
    r0: usize,
    r1: usize,
) {
    const S: usize = 5;
    let fold_m = if RED { _mm512_load_si512(FOLD.0.as_ptr() as *const __m512i) } else { _mm512_setzero_si512() };
    let fold_x = if RED { _mm512_load_si512(FOLD.0.as_ptr().add(16) as *const __m512i) } else { _mm512_setzero_si512() };
    for i in r0..r1 {
        let j = 27 * blk + i;
        let x: [__m512i; LOCK] = core::array::from_fn(|h| _mm512_load_si512((w0.add(32 * 27 * h) as *const __m512i).add(i)));
        let k = kp.add(j * S * LOCK);
        let a = accp.add(j * S * 16);
        macro_rules! run_plain {
            ($mode:ident) => {
                core::arch::asm!(concat!(sms_wide16_5!($mode), "/* {w} {k2} */"),
                    w = in(reg) w0.add(32 * i + 10368), a = in(reg) a, k = in(reg) k, k2 = in(reg) k.add(N * S * LOCK),
                    x0 = inout(zmm_reg) x[0] => _, x1 = inout(zmm_reg) x[1] => _, x2 = inout(zmm_reg) x[2] => _, x3 = inout(zmm_reg) x[3] => _,
                    x4 = inout(zmm_reg) x[4] => _, x5 = inout(zmm_reg) x[5] => _, x6 = inout(zmm_reg) x[6] => _, x7 = inout(zmm_reg) x[7] => _,
                    out("zmm20") _, out("zmm21") _, out("zmm22") _, out("zmm23") _, out("zmm24") _,
                    out("zmm26") _, out("zmm27") _, out("zmm28") _, out("zmm29") _, out("zmm30") _, out("k1") _, options(nostack, preserves_flags))
            };
        }
        macro_rules! run_red {
            ($mode:ident) => {
                core::arch::asm!(concat!(sms_wide16_5!($mode), "/* {w} {k2} */"),
                    w = in(reg) w0.add(32 * i + 10368), a = in(reg) a, k = in(reg) k, k2 = in(reg) k.add(N * S * LOCK),
                    in("zmm27") fold_m, in("zmm28") fold_x,
                    x0 = inout(zmm_reg) x[0] => _, x1 = inout(zmm_reg) x[1] => _, x2 = inout(zmm_reg) x[2] => _, x3 = inout(zmm_reg) x[3] => _,
                    x4 = inout(zmm_reg) x[4] => _, x5 = inout(zmm_reg) x[5] => _, x6 = inout(zmm_reg) x[6] => _, x7 = inout(zmm_reg) x[7] => _,
                    out("zmm20") _, out("zmm21") _, out("zmm22") _, out("zmm23") _, out("zmm24") _,
                    out("zmm26") _, out("zmm29") _, out("zmm30") _, out("k1") _, options(nostack, preserves_flags))
            };
        }
        macro_rules! run_first {
            ($mode:ident) => {
                core::arch::asm!(concat!(sms_wide16_5!($mode), "/* {w} {k2} */"),
                    w = in(reg) w0.add(32 * i + 10368), a = in(reg) a, k = in(reg) k, k2 = in(reg) k.add(N * S * LOCK),
                    b = in(reg) bias.add(j * (S - 1)),
                    x0 = inout(zmm_reg) x[0] => _, x1 = inout(zmm_reg) x[1] => _, x2 = inout(zmm_reg) x[2] => _, x3 = inout(zmm_reg) x[3] => _,
                    x4 = inout(zmm_reg) x[4] => _, x5 = inout(zmm_reg) x[5] => _, x6 = inout(zmm_reg) x[6] => _, x7 = inout(zmm_reg) x[7] => _,
                    out("zmm20") _, out("zmm21") _, out("zmm22") _, out("zmm23") _, out("zmm24") _,
                    out("zmm26") _, out("zmm27") _, out("zmm28") _, out("zmm29") _, out("zmm30") _, out("k1") _, options(nostack, preserves_flags))
            };
        }
        macro_rules! run_red_first {
            ($mode:ident) => {
                core::arch::asm!(concat!(sms_wide16_5!($mode), "/* {w} {k2} */"),
                    w = in(reg) w0.add(32 * i + 10368), a = in(reg) a, k = in(reg) k, k2 = in(reg) k.add(N * S * LOCK),
                    b = in(reg) bias.add(j * (S - 1)),
                    in("zmm27") fold_m, in("zmm28") fold_x,
                    x0 = inout(zmm_reg) x[0] => _, x1 = inout(zmm_reg) x[1] => _, x2 = inout(zmm_reg) x[2] => _, x3 = inout(zmm_reg) x[3] => _,
                    x4 = inout(zmm_reg) x[4] => _, x5 = inout(zmm_reg) x[5] => _, x6 = inout(zmm_reg) x[6] => _, x7 = inout(zmm_reg) x[7] => _,
                    out("zmm20") _, out("zmm21") _, out("zmm22") _, out("zmm23") _, out("zmm24") _,
                    out("zmm26") _, out("zmm29") _, out("zmm30") _, out("k1") _, options(nostack, preserves_flags))
            };
        }
        if RED && FIRST { run_red_first!(reduce_first) }
        else if FIRST { run_first!(plain_first) }
        else if RED { run_red!(reduce) }
        else { run_plain!(plain) }
    }
}

#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vnni")]
unsafe fn wide_sink_rows_7<const RED: bool, const FIRST: bool>(
    kp: *const u32,
    accp: *mut i32,
    bias: *const i32,
    blk: usize,
    w0: *const i16,
    r0: usize,
    r1: usize,
) {
    const S: usize = 7;
    let fold_m = if RED { _mm512_load_si512(FOLD.0.as_ptr() as *const __m512i) } else { _mm512_setzero_si512() };
    let fold_x = if RED { _mm512_load_si512(FOLD.0.as_ptr().add(16) as *const __m512i) } else { _mm512_setzero_si512() };
    for i in r0..r1 {
        let j = 27 * blk + i;
        let x: [__m512i; LOCK] = core::array::from_fn(|h| _mm512_load_si512((w0.add(32 * 27 * h) as *const __m512i).add(i)));
        let k = kp.add(j * S * LOCK);
        let a = accp.add(j * S * 16);
        macro_rules! run_plain {
            ($mode:ident) => {
                core::arch::asm!(concat!(sms_wide16_7!($mode), "/* {w} {k2} */"),
                    w = in(reg) w0.add(32 * i + 10368), a = in(reg) a, k = in(reg) k, k2 = in(reg) k.add(N * S * LOCK),
                    x0 = inout(zmm_reg) x[0] => _, x1 = inout(zmm_reg) x[1] => _, x2 = inout(zmm_reg) x[2] => _, x3 = inout(zmm_reg) x[3] => _,
                    x4 = inout(zmm_reg) x[4] => _, x5 = inout(zmm_reg) x[5] => _, x6 = inout(zmm_reg) x[6] => _, x7 = inout(zmm_reg) x[7] => _,
                    out("zmm20") _, out("zmm21") _, out("zmm22") _, out("zmm23") _, out("zmm24") _, out("zmm25") _, out("zmm26") _,
                    out("zmm27") _, out("zmm28") _, out("zmm29") _, out("zmm30") _, out("k1") _, options(nostack, preserves_flags))
            };
        }
        macro_rules! run_red {
            ($mode:ident) => {
                core::arch::asm!(concat!(sms_wide16_7!($mode), "/* {w} {k2} */"),
                    w = in(reg) w0.add(32 * i + 10368), a = in(reg) a, k = in(reg) k, k2 = in(reg) k.add(N * S * LOCK),
                    in("zmm27") fold_m, in("zmm28") fold_x,
                    x0 = inout(zmm_reg) x[0] => _, x1 = inout(zmm_reg) x[1] => _, x2 = inout(zmm_reg) x[2] => _, x3 = inout(zmm_reg) x[3] => _,
                    x4 = inout(zmm_reg) x[4] => _, x5 = inout(zmm_reg) x[5] => _, x6 = inout(zmm_reg) x[6] => _, x7 = inout(zmm_reg) x[7] => _,
                    out("zmm20") _, out("zmm21") _, out("zmm22") _, out("zmm23") _, out("zmm24") _, out("zmm25") _, out("zmm26") _,
                    out("zmm29") _, out("zmm30") _, out("k1") _, options(nostack, preserves_flags))
            };
        }
        macro_rules! run_first {
            ($mode:ident) => {
                core::arch::asm!(concat!(sms_wide16_7!($mode), "/* {w} {k2} */"),
                    w = in(reg) w0.add(32 * i + 10368), a = in(reg) a, k = in(reg) k, k2 = in(reg) k.add(N * S * LOCK),
                    b = in(reg) bias.add(j * (S - 1)),
                    x0 = inout(zmm_reg) x[0] => _, x1 = inout(zmm_reg) x[1] => _, x2 = inout(zmm_reg) x[2] => _, x3 = inout(zmm_reg) x[3] => _,
                    x4 = inout(zmm_reg) x[4] => _, x5 = inout(zmm_reg) x[5] => _, x6 = inout(zmm_reg) x[6] => _, x7 = inout(zmm_reg) x[7] => _,
                    out("zmm20") _, out("zmm21") _, out("zmm22") _, out("zmm23") _, out("zmm24") _, out("zmm25") _, out("zmm26") _,
                    out("zmm27") _, out("zmm28") _, out("zmm29") _, out("zmm30") _, out("k1") _, options(nostack, preserves_flags))
            };
        }
        macro_rules! run_red_first {
            ($mode:ident) => {
                core::arch::asm!(concat!(sms_wide16_7!($mode), "/* {w} {k2} */"),
                    w = in(reg) w0.add(32 * i + 10368), a = in(reg) a, k = in(reg) k, k2 = in(reg) k.add(N * S * LOCK),
                    b = in(reg) bias.add(j * (S - 1)),
                    in("zmm27") fold_m, in("zmm28") fold_x,
                    x0 = inout(zmm_reg) x[0] => _, x1 = inout(zmm_reg) x[1] => _, x2 = inout(zmm_reg) x[2] => _, x3 = inout(zmm_reg) x[3] => _,
                    x4 = inout(zmm_reg) x[4] => _, x5 = inout(zmm_reg) x[5] => _, x6 = inout(zmm_reg) x[6] => _, x7 = inout(zmm_reg) x[7] => _,
                    out("zmm20") _, out("zmm21") _, out("zmm22") _, out("zmm23") _, out("zmm24") _, out("zmm25") _, out("zmm26") _,
                    out("zmm29") _, out("zmm30") _, out("k1") _, options(nostack, preserves_flags))
            };
        }
        if RED && FIRST { run_red_first!(reduce_first) }
        else if FIRST { run_first!(plain_first) }
        else if RED { run_red!(reduce) }
        else { run_plain!(plain) }
    }
}

#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vnni")]
unsafe fn wide_sink_rows_7_32<const RED: bool, const FIRST: bool>(
    kp: *const u32,
    accp: *mut i32,
    bias: *const i32,
    blk: usize,
    w0: *const i16,
    r0: usize,
    r1: usize,
) {
    const S: usize = 7;
    let fold_m = if RED { _mm512_load_si512(FOLD.0.as_ptr() as *const __m512i) } else { _mm512_setzero_si512() };
    let fold_x = if RED { _mm512_load_si512(FOLD.0.as_ptr().add(16) as *const __m512i) } else { _mm512_setzero_si512() };
    for i in r0..r1 {
        let j = 27 * blk + i;
        let x: [__m512i; LOCK] = core::array::from_fn(|h| _mm512_load_si512((w0.add(32 * 27 * h) as *const __m512i).add(i)));
        let k = kp.add(j * S * LOCK);
        let a = accp.add(j * S * 16);
        macro_rules! run_plain {
            ($mode:ident) => {
                core::arch::asm!(sms_wide32_7!($mode),
                    w = inout(reg) w0.add(32 * i + 10368) => _, a = in(reg) a,
                    k = inout(reg) k => _, k2 = inout(reg) k.add(N * S * LOCK) => _,
                    x0 = inout(zmm_reg) x[0] => _, x1 = inout(zmm_reg) x[1] => _, x2 = inout(zmm_reg) x[2] => _, x3 = inout(zmm_reg) x[3] => _,
                    x4 = inout(zmm_reg) x[4] => _, x5 = inout(zmm_reg) x[5] => _, x6 = inout(zmm_reg) x[6] => _, x7 = inout(zmm_reg) x[7] => _,
                    out("zmm20") _, out("zmm21") _, out("zmm22") _, out("zmm23") _, out("zmm24") _, out("zmm25") _, out("zmm26") _,
                    out("zmm27") _, out("zmm28") _, out("zmm29") _, out("zmm30") _, out("k1") _, options(nostack))
            };
        }
        macro_rules! run_red {
            ($mode:ident) => {
                core::arch::asm!(sms_wide32_7!($mode),
                    w = inout(reg) w0.add(32 * i + 10368) => _, a = in(reg) a,
                    k = inout(reg) k => _, k2 = inout(reg) k.add(N * S * LOCK) => _,
                    in("zmm27") fold_m, in("zmm28") fold_x,
                    x0 = inout(zmm_reg) x[0] => _, x1 = inout(zmm_reg) x[1] => _, x2 = inout(zmm_reg) x[2] => _, x3 = inout(zmm_reg) x[3] => _,
                    x4 = inout(zmm_reg) x[4] => _, x5 = inout(zmm_reg) x[5] => _, x6 = inout(zmm_reg) x[6] => _, x7 = inout(zmm_reg) x[7] => _,
                    out("zmm20") _, out("zmm21") _, out("zmm22") _, out("zmm23") _, out("zmm24") _, out("zmm25") _, out("zmm26") _,
                    out("zmm29") _, out("zmm30") _, out("k1") _, options(nostack))
            };
        }
        macro_rules! run_first {
            ($mode:ident) => {
                core::arch::asm!(sms_wide32_7!($mode),
                    w = inout(reg) w0.add(32 * i + 10368) => _, a = in(reg) a,
                    k = inout(reg) k => _, k2 = inout(reg) k.add(N * S * LOCK) => _,
                    b = in(reg) bias.add(j * (S - 1)),
                    x0 = inout(zmm_reg) x[0] => _, x1 = inout(zmm_reg) x[1] => _, x2 = inout(zmm_reg) x[2] => _, x3 = inout(zmm_reg) x[3] => _,
                    x4 = inout(zmm_reg) x[4] => _, x5 = inout(zmm_reg) x[5] => _, x6 = inout(zmm_reg) x[6] => _, x7 = inout(zmm_reg) x[7] => _,
                    out("zmm20") _, out("zmm21") _, out("zmm22") _, out("zmm23") _, out("zmm24") _, out("zmm25") _, out("zmm26") _,
                    out("zmm27") _, out("zmm28") _, out("zmm29") _, out("zmm30") _, out("k1") _, options(nostack))
            };
        }
        macro_rules! run_red_first {
            ($mode:ident) => {
                core::arch::asm!(sms_wide32_7!($mode),
                    w = inout(reg) w0.add(32 * i + 10368) => _, a = in(reg) a,
                    k = inout(reg) k => _, k2 = inout(reg) k.add(N * S * LOCK) => _,
                    b = in(reg) bias.add(j * (S - 1)),
                    in("zmm27") fold_m, in("zmm28") fold_x,
                    x0 = inout(zmm_reg) x[0] => _, x1 = inout(zmm_reg) x[1] => _, x2 = inout(zmm_reg) x[2] => _, x3 = inout(zmm_reg) x[3] => _,
                    x4 = inout(zmm_reg) x[4] => _, x5 = inout(zmm_reg) x[5] => _, x6 = inout(zmm_reg) x[6] => _, x7 = inout(zmm_reg) x[7] => _,
                    out("zmm20") _, out("zmm21") _, out("zmm22") _, out("zmm23") _, out("zmm24") _, out("zmm25") _, out("zmm26") _,
                    out("zmm29") _, out("zmm30") _, out("k1") _, options(nostack))
            };
        }
        if RED && FIRST { run_red_first!(reduce_first) }
        else if FIRST { run_first!(plain_first) }
        else if RED { run_red!(reduce) }
        else { run_plain!(plain) }
    }
}

#[target_feature(enable = "avx512f,avx512bw")]
unsafe fn finish_stream_pair_blk_interleaved_7(a: &mut SAccN<7>, s0: usize, s1: usize, out: &mut Batch32, blk: usize) {
    let p0 = (a.v.as_mut_ptr() as *mut __m512i).add(s0);
    let p1 = (a.v.as_mut_ptr() as *mut __m512i).add(s1);
    let j0 = 162 * blk;
    let recip = _mm512_set1_epi16(FOLDED_RECIP);
    let q16 = _mm512_set1_epi16(P as i16);
    for j in j0..j0 + 162 {
        let x0 = _mm512_load_si512(p0.add(7 * j));
        let x1 = _mm512_load_si512(p1.add(7 * j));
        let x = _mm512_mask_blend_epi16(0xAAAA_AAAA, x0, _mm512_slli_epi32::<16>(x1));
        let s = _mm512_mask_blend_epi16(0xAAAA_AAAA, _mm512_srai_epi32::<12>(x0), _mm512_slli_epi32::<4>(x1));
        let qh = _mm512_mulhrs_epi16(s, recip);
        let u = _mm512_sub_epi16(x, _mm512_mullo_epi16(qh, q16));
        _mm512_store_si512(out.v[j].as_mut_ptr() as *mut __m512i, u);
    }
}

const D6_WEIGHTS: [(i32, i32); 6] = [
    (1, 0),
    (12, 0),
    (144, 0),
    (1728, 0),
    (20736, 0),
    (248832, 0),
];

#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vnni")]
unsafe fn ipass_a_and_reconstruct_synth_7<const HIGH: bool>(
    b: &Batch32,
    d0: usize,
    total: &mut Total,
) {
    let (q, half, nhalf, correction, zap, za, zbp, zb, kp, k) = gen_small::ipass_a_sms_consts();
    let p = b.v.as_ptr() as *const __m512i;
    let (u0, v0) = D6_WEIGHTS[d0];
    let (u1, v1) = D6_WEIGHTS[d0 + 1];
    let pack = |a: i32, b: i32| _mm512_set1_epi32((a as u16 as u32 | ((b as u16 as u32) << 16)) as i32);
    let (wu, wv) = (pack(u0, u1), pack(v0, v1));
    let wv_neg = pack(-(v0 as i16 as i32), -(v1 as i16 as i32));
    let high = |v: i32| (v - v as i16 as i32) / 65536;
    let (hu, hv) = (pack(high(u0), high(u1)), pack(high(v0), high(v1)));
    let threshold = _mm512_set1_epi16(i16::MAX);
    let mut flag_sink = 0u32;
    for m in 0..81 {
        let (x0, x2, x4, x6) = gen_small::ipass_a_sms_scaled_4(p, m, q, half, nhalf, correction, zap, za, zbp, zb, kp, k);
        let (x1, x3, x5, x7) = gen_small::ipass_a_sms_scaled_4(p, m + 81, q, half, nhalf, correction, zap, za, zbp, zb, kp, k);
        macro_rules! flag {
            ($x:expr, $y:expr) => {{
                let mx = _mm512_cmp_epi16_mask(_mm512_abs_epi16($x), threshold, _MM_CMPINT_NLT);
                let my = _mm512_cmp_epi16_mask(_mm512_abs_epi16($y), threshold, _MM_CMPINT_NLT);
                if _kortestz_mask32_u8(mx, my) == 0 {
                    flag_sink = flag_sink.wrapping_add(mx | my);
                }
            }};
        }
        flag!(x0, x4);
        flag!(x1, x5);
        flag!(x2, x6);
        flag!(x3, x7);
        macro_rules! emit {
            ($k:expr, $a:expr, $b:expr, $op:ident, $wvb:expr) => {{
                let j = m + 81 * $k;
                let pt = total.t[j].as_mut_ptr().cast::<__m512i>();
                if HIGH {
                    let low = $op(_mm512_madd_epi16($a, wu), _mm512_madd_epi16($b, wv));
                    let high = $op(_mm512_madd_epi16($a, hu), _mm512_madd_epi16($b, hv));
                    let ph = total.hi[j].as_mut_ptr().cast::<__m512i>();
                    let (lo, hi) = split_add(_mm512_load_si512(pt), _mm512_load_si512(ph), low, high);
                    _mm512_store_si512(pt, lo);
                    _mm512_store_si512(ph, hi);
                } else {
                    let t = _mm512_dpwssd_epi32(_mm512_load_si512(pt), $a, wu);
                    let t = _mm512_dpwssd_epi32(t, $b, $wvb);
                    _mm512_store_si512(pt, t);
                }
            }};
        }
        emit!(0, x0, x7, _mm512_sub_epi32, wv_neg);
        emit!(1, x1, x0, _mm512_add_epi32, wv);
        emit!(2, x2, x1, _mm512_add_epi32, wv);
        emit!(3, x3, x2, _mm512_add_epi32, wv);
        emit!(4, x4, _mm512_add_epi16(x3, x7), _mm512_add_epi32, wv);
        emit!(5, x5, x4, _mm512_add_epi32, wv);
        emit!(6, x6, x5, _mm512_add_epi32, wv);
        emit!(7, x7, x6, _mm512_add_epi32, wv);
    }
    core::hint::black_box(flag_sink);
}

#[target_feature(enable = "avx512f,avx512bw,avx512vl")]
unsafe fn write_rows_n<const S: usize>(
    acc: &mut SAccN<S>,
    total: &mut Total,
    mu_arr: &[u32; N],
    gc: usize,
    dst: *mut [u32; N],
    mode: RowsMode,
) {
    let zero = _mm512_setzero_si512();
    let mask = _mm512_set1_epi32(TAIL_MODULUS as i32);
    let q = _mm512_set1_epi32(P as i32);
    let pa = acc.v.as_mut_ptr() as *mut __m512i;
    let mut j0 = 0;
    while j0 < N {
        let n = 16.min(N - j0);
        let mut r0 = [zero; 16];
        let mut rt = [zero; 16];
        for s in 0..n {
            let j = j0 + s;
            let v0 = _mm512_load_si512(pa.add(S * j));
            _mm512_store_si512(pa.add(S * j), zero);
            let r = canon_red16::<P>(v0);
            r0[s] = _mm512_mask_sub_epi32(r, _mm512_cmp_epi32_mask(r, q, _MM_CMPINT_NLT), r, q);
            let p = total.t[j].as_mut_ptr().cast::<__m512i>();
            let h = total.hi[j].as_mut_ptr().cast::<__m512i>();
            let low = _mm512_load_si512(p);
            let high = reduce_hi55(_mm512_load_si512(h));
            _mm512_store_si512(p, zero);
            _mm512_store_si512(h, zero);
            let mu = if mode == RowsMode::First || mode == RowsMode::Middle { 0 } else { mu_arr[j] as i32 };
            let value = _mm512_add_epi32(_mm512_or_si512(low, _mm512_slli_epi32::<16>(high)), _mm512_set1_epi32(mu));
            rt[s] = _mm512_mask_sub_epi32(value, _mm512_cmp_epi32_mask(value, mask, _MM_CMPINT_NLT), value, mask);
        }
        let c0 = transpose16x16_u32(&r0);
        let ct = transpose16x16_u32(&rt);
        let m = if n == 16 { 0xFFFF } else { (1u16 << n) - 1 };
        for c in 0..gc {
            let (db, dt) = ((dst.add(2 * c) as *mut i32).add(j0), (dst.add(2 * c + 1) as *mut i32).add(j0));
            let (mut b, mut t) = (c0[c], ct[c]);
            if mode == RowsMode::Second || mode == RowsMode::Middle {
                b = _mm512_add_epi32(b, _mm512_maskz_loadu_epi32(m, db));
                b = _mm512_mask_sub_epi32(b, _mm512_cmp_epi32_mask(b, q, _MM_CMPINT_NLT), b, q);
                t = _mm512_add_epi32(t, _mm512_maskz_loadu_epi32(m, dt));
                t = _mm512_mask_sub_epi32(t, _mm512_cmp_epu32_mask(t, mask, _MM_CMPINT_NLT), t, mask);
            }
            _mm512_mask_storeu_epi32(db, m, b);
            _mm512_mask_storeu_epi32(dt, m, t);
        }
        j0 += 16;
    }
}

#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,avx512vbmi2,avx512vnni,gfni")]
unsafe fn group_synth<const S: usize, const CP: usize, const FP: usize, const DO_DRAIN: bool, const STEP32: bool, const TAIL_MODE: u8, const SKIP_SINK: bool, F: FnMut(usize)>(
    cols: &[&[B128]],
    key: &SyntheticKey<S>,
    np: usize,
    range: core::ops::Range<usize>,
    lock: &std::sync::Mutex<usize>,
    ws: &mut SmsWorkerN<S>,
    dst: *mut [u32; N],
    mut sync: F,
) {
    let g = cols.len();
    let hl = np / 2;
    let cph = hl.div_ceil(CP);
    let lock_words = N * S * LOCK;
    static ZERO64: [B128; 8 * 16] = [B128::ZERO; 8 * 16];
    let kbase = key.pairs.as_ptr();
    fill_stream_n(&mut ws.acc[0], 0, fold_bias(folds_in_range_cp(np, CP, FP, range.clone())));
    let first_chunk = chunk_at_cp(np, CP, range.start);
    let mut bias = key.mur.as_ptr().add(first_chunk * N * (S - 1));
    let acc = ws.acc[0].v.as_mut_ptr() as *mut i32;
    let w = ws.w.as_mut_ptr() as *mut i16;
    let mut b = range.start;
    let end = range.end;
    while b < end {
        let local = b % hl;
        let ic = local % CP;
        let limit = (FP - ic % FP).min(CP - ic).min(hl - local).min(end - b);
        let step = if STEP32 && S == 7 && limit >= 32 { 32 } else { 16 };
        debug_assert!(limit >= step);
        let idx = ws.idx.as_mut_ptr();
        let mut cols16: [*const B128; 16] = core::array::from_fn(|l| {
            if l < g { cols[l].as_ptr().add(8 * b) } else { ZERO64.as_ptr() }
        });
        let mut source = |_h: usize, out: *mut crate::simd::transpose_f162::SmsR3PairIndex32| {
            if _h == 0 && 1 < step {
                for l in 0..g {
                    let p = cols16[l].wrapping_add(8).cast::<i8>();
                    _mm_prefetch::<_MM_HINT_T1>(p);
                    _mm_prefetch::<_MM_HINT_T1>(p.wrapping_add(64));
                }
            }
            if _h + 2 < step {
                for l in 0..g {
                    let p = cols16[l].wrapping_add(16).cast::<i8>();
                    _mm_prefetch::<_MM_HINT_T1>(p);
                    _mm_prefetch::<_MM_HINT_T1>(p.wrapping_add(64));
                }
            } else if _h + 1 == step && b + step < end {
                for l in 0..g {
                    let p = cols16[l].wrapping_add(8).cast::<i8>();
                    _mm_prefetch::<_MM_HINT_T1>(p);
                    _mm_prefetch::<_MM_HINT_T1>(p.wrapping_add(64));
                }
            }
            if _h & 1 == 1 {
                crate::simd::transpose_f162::slice_b128_cols16_r3pair_pair_second_into(&cols16, out.sub(1), &mut *out);
            } else {
                crate::simd::transpose_f162::slice_b128_cols16_r3pair_into(&cols16, &mut *out);
            }
            for p in &mut cols16 { *p = p.add(8); }
        };
        let k = kbase.add((b / LOCK) * lock_words);
        let first = local % CP == 0;
        let e = b + step;
        let local_end = e - (e - 1) / hl * hl;
        let is_chunk_end = local_end % CP == 0 || local_end == hl;
        let fold_now = (ic + step) % FP == 0 || is_chunk_end;
        if step == 32 {
            let f: unsafe fn(*const u32, *mut i32, *const i32, usize, *const i16, usize, usize) = match (fold_now, first) {
                (true, true) => wide_sink_rows_7_32::<true, true>,
                (false, true) => wide_sink_rows_7_32::<false, true>,
                (true, false) => wide_sink_rows_7_32::<true, false>,
                (false, false) => wide_sink_rows_7_32::<false, false>,
            };
            let mut sk = WideSinkDynN::<32> { k, acc, b: bias, f };
            vb::ntt_bin_batch32_r3pair_source_prepacked::<P, 32, true, true, _, _>(idx, w, &mut sk, &mut source);
        } else {
            let f: unsafe fn(*const u32, *mut i32, *const i32, usize, *const i16, usize, usize) = if S == 5 {
                match (fold_now, first) {
                    (true, true) => wide_sink_rows_5::<true, true>,
                    (false, true) => wide_sink_rows_5::<false, true>,
                    (true, false) => wide_sink_rows_5::<true, false>,
                    (false, false) => wide_sink_rows_5::<false, false>,
                }
            } else {
                match (fold_now, first) {
                    (true, true) => wide_sink_rows_7::<true, true>,
                    (false, true) => wide_sink_rows_7::<false, true>,
                    (true, false) => wide_sink_rows_7::<true, false>,
                    (false, false) => wide_sink_rows_7::<false, false>,
                }
            };
            let mut sk = WideSinkDynN::<16> { k, acc, b: bias, f };
            vb::ntt_bin_batch32_r3pair_source_mode::<P, 16, true, true, TAIL_MODE, SKIP_SINK, _, _>(idx, w, &mut sk, &mut source);
        }
        sync(e);
        if is_chunk_end {
            let eh = (e - 1) / hl;
            let chunk = eh * cph + (local_end - 1) / CP;
            if chunk + 1 < 2 * cph {
                bias = key.mur.as_ptr().add((chunk + 1) * N * (S - 1));
            }
            if DO_DRAIN && S == 7 {
                let acc7 = &mut *(&mut ws.acc[0] as *mut SAccN<S> as *mut SAccN<7>);
                for d in (0..6).step_by(2) {
                    let pd = &mut ws.pend[0];
                    for blk in 0..4 {
                        finish_stream_pair_blk_interleaved_7(acc7, 1 + d, 2 + d, pd, blk);
                        gen_small::intt_sms_scaled_blk_9721(pd, blk);
                    }
                    if d < 4 {
                        ipass_a_and_reconstruct_synth_7::<false>(pd, d, &mut ws.total[0]);
                    } else {
                        ipass_a_and_reconstruct_synth_7::<true>(pd, d, &mut ws.total[0]);
                    }
                }
            }
        }
        b += step;
    }
    if !SKIP_SINK {
        let mut done = lock.lock().unwrap();
        let len = end - range.start;
        let mode = if *done == 0 { RowsMode::First } else if *done + len < np { RowsMode::Middle } else { RowsMode::Second };
        write_rows_n(&mut ws.acc[0], &mut ws.total[0], &key.mu, g, dst, mode);
        *done += len;
    }
}

fn run_synth_commit<const S: usize, const CP: usize, const FP: usize, const DO_DRAIN: bool, const STEP32: bool, const TAIL_SPLIT: bool, const LEAD: usize, const STAGGER: bool, const TAIL_MODE: u8, const SKIP_SINK: bool>(
    key: &SyntheticKey<S>,
    columns: &[&[B128]],
    workers: usize,
) -> Vec<[u32; N]> {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    let len = columns[0].len();
    let np = len / 8;
    let hl = np / 2;
    let cph = hl.div_ceil(CP);
    let g = 16usize;
    let groups = columns.len().div_ceil(g);
    let mut rows = Vec::<[u32; N]>::with_capacity(columns.len() * 2);
    let dst = rows.as_mut_ptr() as usize;
    let total_bytes = columns.len() * 2 * core::mem::size_of::<[u32; N]>();
    let pages = total_bytes.div_ceil(2 << 20);
    if pages > 1 && workers > 1 {
        let runners = pages.min(workers);
        crate::par::pool().run(runners, |p| {
            let mut idx = p;
            while idx < pages {
                unsafe { core::ptr::write_volatile((dst + (idx << 21)) as *mut u8, 0) };
                idx += runners;
            }
        });
    }
    let placement = crate::par::CorePlacement::for_sibling_pairs(workers).expect("sibling pairs");
    let pairs = workers / 2;
    let mut schedule: Vec<(usize, core::ops::Range<usize>)> = Vec::with_capacity(groups * 2 + 16);
    if TAIL_SPLIT && groups >= 8 && cph > 2 {
        let tail_groups = 4usize;
        let sub_chunks = 2usize;
        let head = groups - tail_groups;
        for gi in 0..groups {
            schedule.push((gi, 0..hl));
        }
        for gi in 0..head {
            schedule.push((gi, hl..np));
        }
        let at = |c: usize| hl + (c * CP).min(hl);
        let mut c = 0usize;
        while c < cph {
            let nc = (c + sub_chunks).min(cph);
            let r = at(c)..at(nc);
            for gi in head..groups {
                schedule.push((gi, r.clone()));
            }
            c = nc;
        }
    } else {
        for r in [0..hl, hl..np] {
            for gi in 0..groups {
                schedule.push((gi, r.clone()));
            }
        }
    }
    let units = schedule.len();
    let locks: Vec<std::sync::Mutex<usize>> = (0..groups).map(|_| std::sync::Mutex::new(0)).collect();
    let next = AtomicUsize::new(0);
    let pending: Vec<std::sync::Mutex<Option<usize>>> = (0..pairs).map(|_| std::sync::Mutex::new(None)).collect();
    let done: Vec<Progress> = (0..2 * pairs).map(|_| Progress(AtomicUsize::new(0))).collect();
    let coupled: Vec<AtomicBool> = (0..pairs).map(|_| AtomicBool::new(true)).collect();
    let taken: Vec<AtomicBool> = (0..2 * pairs).map(|_| AtomicBool::new(false)).collect();
    let started = AtomicUsize::new(0);
    let waitpkg = has_waitpkg();
    crate::par::pool().run(2 * pairs, |_| {
        let worker = placement.claim(&taken);
        let _guard = placement.pin(worker);
        started.fetch_add(1, Ordering::AcqRel);
        for _ in 0..4 {
            if started.load(Ordering::Acquire) == 2 * pairs { break; }
            std::thread::yield_now();
        }
        let pair = worker / 2;
        let mine = &done[worker].0;
        let other = &done[worker ^ 1].0;
        let coupled = &coupled[pair];
        let mut ws: Option<SmsWorkerN<S>> = None;
        let mut progressed = 0usize;
        loop {
            let unit = {
                let mut left = pending[pair].lock().unwrap();
                match left.take() {
                    Some(u) => Some(u),
                    None => {
                        let two = coupled.load(Ordering::Relaxed);
                        let u = next.fetch_add(if two { 2 } else { 1 }, Ordering::Relaxed);
                        if two && u + 1 < units { *left = Some(u + 1); }
                        (u < units).then_some(u)
                    }
                }
            };
            let Some(u) = unit else { break };
            let (gi, ref range) = schedule[u];
            let ws = ws.get_or_insert_with(|| SmsWorkerN::new(STEP32));
            let lo = gi * g;
            let n = g.min(columns.len() - lo);
            let (from, base) = (range.start, progressed);
            unsafe {
                group_synth::<S, CP, FP, DO_DRAIN, STEP32, TAIL_MODE, SKIP_SINK, _>(
                    &columns[lo..lo + n],
                    key,
                    np,
                    range.clone(),
                    &locks[gi],
                    ws,
                    (dst as *mut [u32; N]).add(2 * lo),
                    |b_done| {
                        let d = base + (b_done - from);
                        mine.store(d, Ordering::Release);
                        if !coupled.load(Ordering::Relaxed) { return; }
                        let o = other.load(Ordering::Acquire);
                        if o + LEAD >= d || o + 8 * LEAD < d { return; }
                        let mut start: Option<std::time::Instant> = None;
                        let mut spins = 0u32;
                        while other.load(Ordering::Acquire) + LEAD < d {
                            if waitpkg {
                                umwait_on(other as *const AtomicUsize as *const u8, || other.load(Ordering::Acquire) + LEAD >= d);
                            } else {
                                core::hint::spin_loop();
                            }
                            spins += 1;
                            if (waitpkg || spins % 64 == 0) && start.get_or_insert_with(std::time::Instant::now).elapsed() > SIBLING_WAIT {
                                coupled.store(false, Ordering::Relaxed);
                                return;
                            }
                        }
                        if waitpkg && STAGGER {
                            core::arch::asm!(".byte 0xf3, 0x0f, 0xae, 0xf0", in("rax") mine as *const AtomicUsize as *const u8, options(nostack, preserves_flags));
                            let deadline = core::arch::x86_64::_rdtsc().wrapping_add(6 * SIBLING_UMWAIT_TSC);
                            core::arch::asm!(".byte 0xf2, 0x0f, 0xae, 0xf1", in("ecx") 1u32, in("eax") deadline as u32, in("edx") (deadline >> 32) as u32, options(nostack));
                        }
                    },
                );
            }
            progressed += range.end - from;
            mine.store(progressed, Ordering::Release);
        }
        mine.store(usize::MAX / 2, Ordering::Release);
    });
    if SKIP_SINK {
        return Vec::new();
    }
    unsafe { rows.set_len(columns.len() * 2) };
    rows
}

pub fn bench_d6_base_pft0(key: &SyntheticKey<7>, columns: &[&[B128]], workers: usize) -> Vec<[u32; N]> {
    run_synth_commit::<7, 208, 64, true, false, false, 16, true, 0, false>(key, columns, workers)
}

pub fn bench_d6_base_pfw_orig(key: &SyntheticKey<7>, columns: &[&[B128]], workers: usize) -> Vec<[u32; N]> {
    run_synth_commit::<7, 208, 64, true, false, false, 16, true, 1, false>(key, columns, workers)
}

pub fn bench_d6_fused_nopf(key: &SyntheticKey<7>, columns: &[&[B128]], workers: usize) -> Vec<[u32; N]> {
    run_synth_commit::<7, 208, 64, true, false, false, 16, true, 2, false>(key, columns, workers)
}

pub fn bench_d6_fused_pfwo(key: &SyntheticKey<7>, columns: &[&[B128]], workers: usize) -> Vec<[u32; N]> {
    run_synth_commit::<7, 208, 64, true, false, false, 16, true, 3, false>(key, columns, workers)
}

pub fn bench_ntt_base_pft0(key: &SyntheticKey<7>, columns: &[&[B128]], workers: usize) -> Vec<[u32; N]> {
    run_synth_commit::<7, 208, 64, false, false, false, 16, true, 0, true>(key, columns, workers)
}

pub fn bench_ntt_base_pfw_orig(key: &SyntheticKey<7>, columns: &[&[B128]], workers: usize) -> Vec<[u32; N]> {
    run_synth_commit::<7, 208, 64, false, false, false, 16, true, 1, true>(key, columns, workers)
}

pub fn bench_ntt_fused_nopf(key: &SyntheticKey<7>, columns: &[&[B128]], workers: usize) -> Vec<[u32; N]> {
    run_synth_commit::<7, 208, 64, false, false, false, 16, true, 2, true>(key, columns, workers)
}

pub fn bench_ntt_fused_pfwo(key: &SyntheticKey<7>, columns: &[&[B128]], workers: usize) -> Vec<[u32; N]> {
    run_synth_commit::<7, 208, 64, false, false, false, 16, true, 3, true>(key, columns, workers)
}
