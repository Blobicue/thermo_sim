// Lean compiler output
// Module: FormalLean
// Imports: public import Init public meta import Init
#include <lean/lean.h>
#if defined(__clang__)
#pragma clang diagnostic ignored "-Wunused-parameter"
#pragma clang diagnostic ignored "-Wunused-label"
#elif defined(__GNUC__) && !defined(__CLANG__)
#pragma GCC diagnostic ignored "-Wunused-parameter"
#pragma GCC diagnostic ignored "-Wunused-label"
#pragma GCC diagnostic ignored "-Wunused-but-set-variable"
#endif
#ifdef __cplusplus
extern "C" {
#endif
uint8_t lean_nat_dec_eq(lean_object*, lean_object*);
uint8_t lean_nat_dec_le(lean_object*, lean_object*);
lean_object* l_Nat_reprFast(lean_object*);
lean_object* l_Repr_addAppParen(lean_object*, lean_object*);
uint8_t lean_nat_dec_le(lean_object*, lean_object*);
lean_object* lean_nat_to_int(lean_object*);
lean_object* lean_nat_add(lean_object*, lean_object*);
lean_object* lean_nat_mod(lean_object*, lean_object*);
lean_object* lean_nat_sub(lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_foldPhases(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_foldPhases___boxed(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_foldPhases_match__1_splitter___redArg(lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_foldPhases_match__1_splitter(lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_ctorIdx(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_ctorIdx___boxed(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_ctorElim(lean_object*, lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_ctorElim___boxed(lean_object*, lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Var_elim___redArg(lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Var_elim(lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Not_elim___redArg(lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Not_elim(lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_And_elim___redArg(lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_And_elim(lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Or_elim___redArg(lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Or_elim(lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Xor_elim___redArg(lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Xor_elim(lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_instDecidableEqPropAst_decEq(lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instDecidableEqPropAst_decEq___boxed(lean_object*, lean_object*);
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_instDecidableEqPropAst(lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instDecidableEqPropAst___boxed(lean_object*, lean_object*);
static const lean_string_object lp_FormalLean_FormalLean_instReprPropAst_repr___closed__0_value = {.m_header = {.m_rc = 0, .m_cs_sz = 0, .m_other = 0, .m_tag = 249}, .m_size = 23, .m_capacity = 23, .m_length = 22, .m_data = "FormalLean.PropAst.Var"};
static const lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr___closed__0 = (const lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__0_value;
static const lean_ctor_object lp_FormalLean_FormalLean_instReprPropAst_repr___closed__1_value = {.m_header = {.m_rc = 0, .m_cs_sz = sizeof(lean_ctor_object) + sizeof(void*)*1 + 0, .m_other = 1, .m_tag = 3}, .m_objs = {((lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__0_value)}};
static const lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr___closed__1 = (const lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__1_value;
static const lean_ctor_object lp_FormalLean_FormalLean_instReprPropAst_repr___closed__2_value = {.m_header = {.m_rc = 0, .m_cs_sz = sizeof(lean_ctor_object) + sizeof(void*)*2 + 0, .m_other = 2, .m_tag = 5}, .m_objs = {((lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__1_value),((lean_object*)(((size_t)(1) << 1) | 1))}};
static const lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr___closed__2 = (const lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__2_value;
static lean_once_cell_t lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3_once = LEAN_ONCE_CELL_INITIALIZER;
static lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3;
static lean_once_cell_t lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4_once = LEAN_ONCE_CELL_INITIALIZER;
static lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4;
static const lean_string_object lp_FormalLean_FormalLean_instReprPropAst_repr___closed__5_value = {.m_header = {.m_rc = 0, .m_cs_sz = 0, .m_other = 0, .m_tag = 249}, .m_size = 23, .m_capacity = 23, .m_length = 22, .m_data = "FormalLean.PropAst.Not"};
static const lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr___closed__5 = (const lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__5_value;
static const lean_ctor_object lp_FormalLean_FormalLean_instReprPropAst_repr___closed__6_value = {.m_header = {.m_rc = 0, .m_cs_sz = sizeof(lean_ctor_object) + sizeof(void*)*1 + 0, .m_other = 1, .m_tag = 3}, .m_objs = {((lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__5_value)}};
static const lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr___closed__6 = (const lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__6_value;
static const lean_ctor_object lp_FormalLean_FormalLean_instReprPropAst_repr___closed__7_value = {.m_header = {.m_rc = 0, .m_cs_sz = sizeof(lean_ctor_object) + sizeof(void*)*2 + 0, .m_other = 2, .m_tag = 5}, .m_objs = {((lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__6_value),((lean_object*)(((size_t)(1) << 1) | 1))}};
static const lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr___closed__7 = (const lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__7_value;
static const lean_string_object lp_FormalLean_FormalLean_instReprPropAst_repr___closed__8_value = {.m_header = {.m_rc = 0, .m_cs_sz = 0, .m_other = 0, .m_tag = 249}, .m_size = 23, .m_capacity = 23, .m_length = 22, .m_data = "FormalLean.PropAst.And"};
static const lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr___closed__8 = (const lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__8_value;
static const lean_ctor_object lp_FormalLean_FormalLean_instReprPropAst_repr___closed__9_value = {.m_header = {.m_rc = 0, .m_cs_sz = sizeof(lean_ctor_object) + sizeof(void*)*1 + 0, .m_other = 1, .m_tag = 3}, .m_objs = {((lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__8_value)}};
static const lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr___closed__9 = (const lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__9_value;
static const lean_ctor_object lp_FormalLean_FormalLean_instReprPropAst_repr___closed__10_value = {.m_header = {.m_rc = 0, .m_cs_sz = sizeof(lean_ctor_object) + sizeof(void*)*2 + 0, .m_other = 2, .m_tag = 5}, .m_objs = {((lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__9_value),((lean_object*)(((size_t)(1) << 1) | 1))}};
static const lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr___closed__10 = (const lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__10_value;
static const lean_string_object lp_FormalLean_FormalLean_instReprPropAst_repr___closed__11_value = {.m_header = {.m_rc = 0, .m_cs_sz = 0, .m_other = 0, .m_tag = 249}, .m_size = 22, .m_capacity = 22, .m_length = 21, .m_data = "FormalLean.PropAst.Or"};
static const lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr___closed__11 = (const lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__11_value;
static const lean_ctor_object lp_FormalLean_FormalLean_instReprPropAst_repr___closed__12_value = {.m_header = {.m_rc = 0, .m_cs_sz = sizeof(lean_ctor_object) + sizeof(void*)*1 + 0, .m_other = 1, .m_tag = 3}, .m_objs = {((lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__11_value)}};
static const lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr___closed__12 = (const lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__12_value;
static const lean_ctor_object lp_FormalLean_FormalLean_instReprPropAst_repr___closed__13_value = {.m_header = {.m_rc = 0, .m_cs_sz = sizeof(lean_ctor_object) + sizeof(void*)*2 + 0, .m_other = 2, .m_tag = 5}, .m_objs = {((lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__12_value),((lean_object*)(((size_t)(1) << 1) | 1))}};
static const lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr___closed__13 = (const lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__13_value;
static const lean_string_object lp_FormalLean_FormalLean_instReprPropAst_repr___closed__14_value = {.m_header = {.m_rc = 0, .m_cs_sz = 0, .m_other = 0, .m_tag = 249}, .m_size = 23, .m_capacity = 23, .m_length = 22, .m_data = "FormalLean.PropAst.Xor"};
static const lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr___closed__14 = (const lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__14_value;
static const lean_ctor_object lp_FormalLean_FormalLean_instReprPropAst_repr___closed__15_value = {.m_header = {.m_rc = 0, .m_cs_sz = sizeof(lean_ctor_object) + sizeof(void*)*1 + 0, .m_other = 1, .m_tag = 3}, .m_objs = {((lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__14_value)}};
static const lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr___closed__15 = (const lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__15_value;
static const lean_ctor_object lp_FormalLean_FormalLean_instReprPropAst_repr___closed__16_value = {.m_header = {.m_rc = 0, .m_cs_sz = sizeof(lean_ctor_object) + sizeof(void*)*2 + 0, .m_other = 2, .m_tag = 5}, .m_objs = {((lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__15_value),((lean_object*)(((size_t)(1) << 1) | 1))}};
static const lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr___closed__16 = (const lean_object*)&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__16_value;
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr(lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr___boxed(lean_object*, lean_object*);
static const lean_closure_object lp_FormalLean_FormalLean_instReprPropAst___closed__0_value = {.m_header = {.m_rc = 0, .m_cs_sz = sizeof(lean_closure_object) + sizeof(void*)*0, .m_other = 0, .m_tag = 245}, .m_fun = (void*)lp_FormalLean_FormalLean_instReprPropAst_repr___boxed, .m_arity = 2, .m_num_fixed = 0, .m_objs = {} };
static const lean_object* lp_FormalLean_FormalLean_instReprPropAst___closed__0 = (const lean_object*)&lp_FormalLean_FormalLean_instReprPropAst___closed__0_value;
LEAN_EXPORT const lean_object* lp_FormalLean_FormalLean_instReprPropAst = (const lean_object*)&lp_FormalLean_FormalLean_instReprPropAst___closed__0_value;
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_evalAst(lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_evalAst___boxed(lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_instReprPropAst_repr_match__1_splitter___redArg(lean_object*, lean_object*, lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_instReprPropAst_repr_match__1_splitter(lean_object*, lean_object*, lean_object*, lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_ctorIdx(uint8_t);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_ctorIdx___boxed(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_toCtorIdx(uint8_t);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_toCtorIdx___boxed(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_ctorElim___redArg(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_ctorElim___redArg___boxed(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_ctorElim(lean_object*, lean_object*, uint8_t, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_ctorElim___boxed(lean_object*, lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma1_elim___redArg(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma1_elim___redArg___boxed(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma1_elim(lean_object*, uint8_t, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma1_elim___boxed(lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma2_elim___redArg(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma2_elim___redArg___boxed(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma2_elim(lean_object*, uint8_t, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma2_elim___boxed(lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma1Inv_elim___redArg(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma1Inv_elim___redArg___boxed(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma1Inv_elim(lean_object*, uint8_t, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma1Inv_elim___boxed(lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma2Inv_elim___redArg(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma2Inv_elim___redArg___boxed(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma2Inv_elim(lean_object*, uint8_t, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma2Inv_elim___boxed(lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_BraidGen_ofNat(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_ofNat___boxed(lean_object*);
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_instDecidableEqBraidGen(uint8_t, uint8_t);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instDecidableEqBraidGen___boxed(lean_object*, lean_object*);
static const lean_string_object lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__0_value = {.m_header = {.m_rc = 0, .m_cs_sz = 0, .m_other = 0, .m_tag = 249}, .m_size = 27, .m_capacity = 27, .m_length = 26, .m_data = "FormalLean.BraidGen.Sigma1"};
static const lean_object* lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__0 = (const lean_object*)&lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__0_value;
static const lean_ctor_object lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__1_value = {.m_header = {.m_rc = 0, .m_cs_sz = sizeof(lean_ctor_object) + sizeof(void*)*1 + 0, .m_other = 1, .m_tag = 3}, .m_objs = {((lean_object*)&lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__0_value)}};
static const lean_object* lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__1 = (const lean_object*)&lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__1_value;
static const lean_string_object lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__2_value = {.m_header = {.m_rc = 0, .m_cs_sz = 0, .m_other = 0, .m_tag = 249}, .m_size = 27, .m_capacity = 27, .m_length = 26, .m_data = "FormalLean.BraidGen.Sigma2"};
static const lean_object* lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__2 = (const lean_object*)&lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__2_value;
static const lean_ctor_object lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__3_value = {.m_header = {.m_rc = 0, .m_cs_sz = sizeof(lean_ctor_object) + sizeof(void*)*1 + 0, .m_other = 1, .m_tag = 3}, .m_objs = {((lean_object*)&lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__2_value)}};
static const lean_object* lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__3 = (const lean_object*)&lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__3_value;
static const lean_string_object lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__4_value = {.m_header = {.m_rc = 0, .m_cs_sz = 0, .m_other = 0, .m_tag = 249}, .m_size = 30, .m_capacity = 30, .m_length = 29, .m_data = "FormalLean.BraidGen.Sigma1Inv"};
static const lean_object* lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__4 = (const lean_object*)&lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__4_value;
static const lean_ctor_object lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__5_value = {.m_header = {.m_rc = 0, .m_cs_sz = sizeof(lean_ctor_object) + sizeof(void*)*1 + 0, .m_other = 1, .m_tag = 3}, .m_objs = {((lean_object*)&lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__4_value)}};
static const lean_object* lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__5 = (const lean_object*)&lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__5_value;
static const lean_string_object lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__6_value = {.m_header = {.m_rc = 0, .m_cs_sz = 0, .m_other = 0, .m_tag = 249}, .m_size = 30, .m_capacity = 30, .m_length = 29, .m_data = "FormalLean.BraidGen.Sigma2Inv"};
static const lean_object* lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__6 = (const lean_object*)&lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__6_value;
static const lean_ctor_object lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__7_value = {.m_header = {.m_rc = 0, .m_cs_sz = sizeof(lean_ctor_object) + sizeof(void*)*1 + 0, .m_other = 1, .m_tag = 3}, .m_objs = {((lean_object*)&lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__6_value)}};
static const lean_object* lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__7 = (const lean_object*)&lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__7_value;
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instReprBraidGen_repr(uint8_t, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instReprBraidGen_repr___boxed(lean_object*, lean_object*);
static const lean_closure_object lp_FormalLean_FormalLean_instReprBraidGen___closed__0_value = {.m_header = {.m_rc = 0, .m_cs_sz = sizeof(lean_closure_object) + sizeof(void*)*0, .m_other = 0, .m_tag = 245}, .m_fun = (void*)lp_FormalLean_FormalLean_instReprBraidGen_repr___boxed, .m_arity = 2, .m_num_fixed = 0, .m_objs = {} };
static const lean_object* lp_FormalLean_FormalLean_instReprBraidGen___closed__0 = (const lean_object*)&lp_FormalLean_FormalLean_instReprBraidGen___closed__0_value;
LEAN_EXPORT const lean_object* lp_FormalLean_FormalLean_instReprBraidGen = (const lean_object*)&lp_FormalLean_FormalLean_instReprBraidGen___closed__0_value;
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_instBEqBraidGen_beq(uint8_t, uint8_t);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instBEqBraidGen_beq___boxed(lean_object*, lean_object*);
static const lean_closure_object lp_FormalLean_FormalLean_instBEqBraidGen___closed__0_value = {.m_header = {.m_rc = 0, .m_cs_sz = sizeof(lean_closure_object) + sizeof(void*)*0, .m_other = 0, .m_tag = 245}, .m_fun = (void*)lp_FormalLean_FormalLean_instBEqBraidGen_beq___boxed, .m_arity = 2, .m_num_fixed = 0, .m_objs = {} };
static const lean_object* lp_FormalLean_FormalLean_instBEqBraidGen___closed__0 = (const lean_object*)&lp_FormalLean_FormalLean_instBEqBraidGen___closed__0_value;
LEAN_EXPORT const lean_object* lp_FormalLean_FormalLean_instBEqBraidGen = (const lean_object*)&lp_FormalLean_FormalLean_instBEqBraidGen___closed__0_value;
LEAN_EXPORT uint8_t lp_FormalLean_List_beq___at___00FormalLean_isYangBaxterPair_spec__0(lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_List_beq___at___00FormalLean_isYangBaxterPair_spec__0___boxed(lean_object*, lean_object*);
static const lean_ctor_object lp_FormalLean_FormalLean_isYangBaxterPair___closed__0_value = {.m_header = {.m_rc = 0, .m_cs_sz = sizeof(lean_ctor_object) + sizeof(void*)*2 + 0, .m_other = 2, .m_tag = 1}, .m_objs = {((lean_object*)(((size_t)(0) << 1) | 1)),((lean_object*)(((size_t)(0) << 1) | 1))}};
static const lean_object* lp_FormalLean_FormalLean_isYangBaxterPair___closed__0 = (const lean_object*)&lp_FormalLean_FormalLean_isYangBaxterPair___closed__0_value;
static const lean_ctor_object lp_FormalLean_FormalLean_isYangBaxterPair___closed__1_value = {.m_header = {.m_rc = 0, .m_cs_sz = sizeof(lean_ctor_object) + sizeof(void*)*2 + 0, .m_other = 2, .m_tag = 1}, .m_objs = {((lean_object*)(((size_t)(1) << 1) | 1)),((lean_object*)&lp_FormalLean_FormalLean_isYangBaxterPair___closed__0_value)}};
static const lean_object* lp_FormalLean_FormalLean_isYangBaxterPair___closed__1 = (const lean_object*)&lp_FormalLean_FormalLean_isYangBaxterPair___closed__1_value;
static const lean_ctor_object lp_FormalLean_FormalLean_isYangBaxterPair___closed__2_value = {.m_header = {.m_rc = 0, .m_cs_sz = sizeof(lean_ctor_object) + sizeof(void*)*2 + 0, .m_other = 2, .m_tag = 1}, .m_objs = {((lean_object*)(((size_t)(0) << 1) | 1)),((lean_object*)&lp_FormalLean_FormalLean_isYangBaxterPair___closed__1_value)}};
static const lean_object* lp_FormalLean_FormalLean_isYangBaxterPair___closed__2 = (const lean_object*)&lp_FormalLean_FormalLean_isYangBaxterPair___closed__2_value;
static const lean_ctor_object lp_FormalLean_FormalLean_isYangBaxterPair___closed__3_value = {.m_header = {.m_rc = 0, .m_cs_sz = sizeof(lean_ctor_object) + sizeof(void*)*2 + 0, .m_other = 2, .m_tag = 1}, .m_objs = {((lean_object*)(((size_t)(1) << 1) | 1)),((lean_object*)(((size_t)(0) << 1) | 1))}};
static const lean_object* lp_FormalLean_FormalLean_isYangBaxterPair___closed__3 = (const lean_object*)&lp_FormalLean_FormalLean_isYangBaxterPair___closed__3_value;
static const lean_ctor_object lp_FormalLean_FormalLean_isYangBaxterPair___closed__4_value = {.m_header = {.m_rc = 0, .m_cs_sz = sizeof(lean_ctor_object) + sizeof(void*)*2 + 0, .m_other = 2, .m_tag = 1}, .m_objs = {((lean_object*)(((size_t)(0) << 1) | 1)),((lean_object*)&lp_FormalLean_FormalLean_isYangBaxterPair___closed__3_value)}};
static const lean_object* lp_FormalLean_FormalLean_isYangBaxterPair___closed__4 = (const lean_object*)&lp_FormalLean_FormalLean_isYangBaxterPair___closed__4_value;
static const lean_ctor_object lp_FormalLean_FormalLean_isYangBaxterPair___closed__5_value = {.m_header = {.m_rc = 0, .m_cs_sz = sizeof(lean_ctor_object) + sizeof(void*)*2 + 0, .m_other = 2, .m_tag = 1}, .m_objs = {((lean_object*)(((size_t)(1) << 1) | 1)),((lean_object*)&lp_FormalLean_FormalLean_isYangBaxterPair___closed__4_value)}};
static const lean_object* lp_FormalLean_FormalLean_isYangBaxterPair___closed__5 = (const lean_object*)&lp_FormalLean_FormalLean_isYangBaxterPair___closed__5_value;
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_isYangBaxterPair(lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_isYangBaxterPair___boxed(lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_fib(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_fib___boxed(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_foldPhases(lean_object* v_x_1_){
_start:
{
if (lean_obj_tag(v_x_1_) == 0)
{
lean_object* v___x_2_; 
v___x_2_ = lean_unsigned_to_nat(0u);
return v___x_2_;
}
else
{
lean_object* v_head_3_; lean_object* v_tail_4_; lean_object* v___x_5_; lean_object* v___x_6_; lean_object* v___x_7_; lean_object* v___x_8_; 
v_head_3_ = lean_ctor_get(v_x_1_, 0);
v_tail_4_ = lean_ctor_get(v_x_1_, 1);
v___x_5_ = lp_FormalLean_FormalLean_foldPhases(v_tail_4_);
v___x_6_ = lean_nat_add(v_head_3_, v___x_5_);
lean_dec(v___x_5_);
v___x_7_ = lean_unsigned_to_nat(8u);
v___x_8_ = lean_nat_mod(v___x_6_, v___x_7_);
lean_dec(v___x_6_);
return v___x_8_;
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_foldPhases___boxed(lean_object* v_x_9_){
_start:
{
lean_object* v_res_10_; 
v_res_10_ = lp_FormalLean_FormalLean_foldPhases(v_x_9_);
lean_dec(v_x_9_);
return v_res_10_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_foldPhases_match__1_splitter___redArg(lean_object* v_x_11_, lean_object* v_h__1_12_, lean_object* v_h__2_13_){
_start:
{
if (lean_obj_tag(v_x_11_) == 0)
{
lean_object* v___x_14_; lean_object* v___x_15_; 
lean_dec(v_h__2_13_);
v___x_14_ = lean_box(0);
v___x_15_ = lean_apply_1(v_h__1_12_, v___x_14_);
return v___x_15_;
}
else
{
lean_object* v_head_16_; lean_object* v_tail_17_; lean_object* v___x_18_; 
lean_dec(v_h__1_12_);
v_head_16_ = lean_ctor_get(v_x_11_, 0);
lean_inc(v_head_16_);
v_tail_17_ = lean_ctor_get(v_x_11_, 1);
lean_inc(v_tail_17_);
lean_dec_ref_known(v_x_11_, 2);
v___x_18_ = lean_apply_2(v_h__2_13_, v_head_16_, v_tail_17_);
return v___x_18_;
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_foldPhases_match__1_splitter(lean_object* v_motive_19_, lean_object* v_x_20_, lean_object* v_h__1_21_, lean_object* v_h__2_22_){
_start:
{
if (lean_obj_tag(v_x_20_) == 0)
{
lean_object* v___x_23_; lean_object* v___x_24_; 
lean_dec(v_h__2_22_);
v___x_23_ = lean_box(0);
v___x_24_ = lean_apply_1(v_h__1_21_, v___x_23_);
return v___x_24_;
}
else
{
lean_object* v_head_25_; lean_object* v_tail_26_; lean_object* v___x_27_; 
lean_dec(v_h__1_21_);
v_head_25_ = lean_ctor_get(v_x_20_, 0);
lean_inc(v_head_25_);
v_tail_26_ = lean_ctor_get(v_x_20_, 1);
lean_inc(v_tail_26_);
lean_dec_ref_known(v_x_20_, 2);
v___x_27_ = lean_apply_2(v_h__2_22_, v_head_25_, v_tail_26_);
return v___x_27_;
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_ctorIdx(lean_object* v_x_28_){
_start:
{
switch(lean_obj_tag(v_x_28_))
{
case 0:
{
lean_object* v___x_29_; 
v___x_29_ = lean_unsigned_to_nat(0u);
return v___x_29_;
}
case 1:
{
lean_object* v___x_30_; 
v___x_30_ = lean_unsigned_to_nat(1u);
return v___x_30_;
}
case 2:
{
lean_object* v___x_31_; 
v___x_31_ = lean_unsigned_to_nat(2u);
return v___x_31_;
}
case 3:
{
lean_object* v___x_32_; 
v___x_32_ = lean_unsigned_to_nat(3u);
return v___x_32_;
}
default: 
{
lean_object* v___x_33_; 
v___x_33_ = lean_unsigned_to_nat(4u);
return v___x_33_;
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_ctorIdx___boxed(lean_object* v_x_34_){
_start:
{
lean_object* v_res_35_; 
v_res_35_ = lp_FormalLean_FormalLean_PropAst_ctorIdx(v_x_34_);
lean_dec_ref(v_x_34_);
return v_res_35_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(lean_object* v_t_36_, lean_object* v_k_37_){
_start:
{
switch(lean_obj_tag(v_t_36_))
{
case 0:
{
lean_object* v_name_38_; lean_object* v___x_39_; 
v_name_38_ = lean_ctor_get(v_t_36_, 0);
lean_inc(v_name_38_);
lean_dec_ref_known(v_t_36_, 1);
v___x_39_ = lean_apply_1(v_k_37_, v_name_38_);
return v___x_39_;
}
case 1:
{
lean_object* v_p_40_; lean_object* v___x_41_; 
v_p_40_ = lean_ctor_get(v_t_36_, 0);
lean_inc_ref(v_p_40_);
lean_dec_ref_known(v_t_36_, 1);
v___x_41_ = lean_apply_1(v_k_37_, v_p_40_);
return v___x_41_;
}
default: 
{
lean_object* v_p_42_; lean_object* v_q_43_; lean_object* v___x_44_; 
v_p_42_ = lean_ctor_get(v_t_36_, 0);
lean_inc_ref(v_p_42_);
v_q_43_ = lean_ctor_get(v_t_36_, 1);
lean_inc_ref(v_q_43_);
lean_dec_ref(v_t_36_);
v___x_44_ = lean_apply_2(v_k_37_, v_p_42_, v_q_43_);
return v___x_44_;
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_ctorElim(lean_object* v_motive_45_, lean_object* v_ctorIdx_46_, lean_object* v_t_47_, lean_object* v_h_48_, lean_object* v_k_49_){
_start:
{
lean_object* v___x_50_; 
v___x_50_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_47_, v_k_49_);
return v___x_50_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_ctorElim___boxed(lean_object* v_motive_51_, lean_object* v_ctorIdx_52_, lean_object* v_t_53_, lean_object* v_h_54_, lean_object* v_k_55_){
_start:
{
lean_object* v_res_56_; 
v_res_56_ = lp_FormalLean_FormalLean_PropAst_ctorElim(v_motive_51_, v_ctorIdx_52_, v_t_53_, v_h_54_, v_k_55_);
lean_dec(v_ctorIdx_52_);
return v_res_56_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Var_elim___redArg(lean_object* v_t_57_, lean_object* v_Var_58_){
_start:
{
lean_object* v___x_59_; 
v___x_59_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_57_, v_Var_58_);
return v___x_59_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Var_elim(lean_object* v_motive_60_, lean_object* v_t_61_, lean_object* v_h_62_, lean_object* v_Var_63_){
_start:
{
lean_object* v___x_64_; 
v___x_64_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_61_, v_Var_63_);
return v___x_64_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Not_elim___redArg(lean_object* v_t_65_, lean_object* v_Not_66_){
_start:
{
lean_object* v___x_67_; 
v___x_67_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_65_, v_Not_66_);
return v___x_67_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Not_elim(lean_object* v_motive_68_, lean_object* v_t_69_, lean_object* v_h_70_, lean_object* v_Not_71_){
_start:
{
lean_object* v___x_72_; 
v___x_72_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_69_, v_Not_71_);
return v___x_72_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_And_elim___redArg(lean_object* v_t_73_, lean_object* v_And_74_){
_start:
{
lean_object* v___x_75_; 
v___x_75_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_73_, v_And_74_);
return v___x_75_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_And_elim(lean_object* v_motive_76_, lean_object* v_t_77_, lean_object* v_h_78_, lean_object* v_And_79_){
_start:
{
lean_object* v___x_80_; 
v___x_80_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_77_, v_And_79_);
return v___x_80_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Or_elim___redArg(lean_object* v_t_81_, lean_object* v_Or_82_){
_start:
{
lean_object* v___x_83_; 
v___x_83_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_81_, v_Or_82_);
return v___x_83_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Or_elim(lean_object* v_motive_84_, lean_object* v_t_85_, lean_object* v_h_86_, lean_object* v_Or_87_){
_start:
{
lean_object* v___x_88_; 
v___x_88_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_85_, v_Or_87_);
return v___x_88_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Xor_elim___redArg(lean_object* v_t_89_, lean_object* v_Xor_90_){
_start:
{
lean_object* v___x_91_; 
v___x_91_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_89_, v_Xor_90_);
return v___x_91_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Xor_elim(lean_object* v_motive_92_, lean_object* v_t_93_, lean_object* v_h_94_, lean_object* v_Xor_95_){
_start:
{
lean_object* v___x_96_; 
v___x_96_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_93_, v_Xor_95_);
return v___x_96_;
}
}
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_instDecidableEqPropAst_decEq(lean_object* v_x_97_, lean_object* v_x_98_){
_start:
{
switch(lean_obj_tag(v_x_97_))
{
case 0:
{
if (lean_obj_tag(v_x_98_) == 0)
{
lean_object* v_name_99_; lean_object* v_name_100_; uint8_t v___x_101_; 
v_name_99_ = lean_ctor_get(v_x_97_, 0);
v_name_100_ = lean_ctor_get(v_x_98_, 0);
v___x_101_ = lean_nat_dec_eq(v_name_99_, v_name_100_);
return v___x_101_;
}
else
{
uint8_t v___x_102_; 
v___x_102_ = 0;
return v___x_102_;
}
}
case 1:
{
if (lean_obj_tag(v_x_98_) == 1)
{
lean_object* v_p_103_; lean_object* v_p_104_; 
v_p_103_ = lean_ctor_get(v_x_97_, 0);
v_p_104_ = lean_ctor_get(v_x_98_, 0);
v_x_97_ = v_p_103_;
v_x_98_ = v_p_104_;
goto _start;
}
else
{
uint8_t v___x_106_; 
v___x_106_ = 0;
return v___x_106_;
}
}
case 2:
{
if (lean_obj_tag(v_x_98_) == 2)
{
lean_object* v_p_107_; lean_object* v_q_108_; lean_object* v_p_109_; lean_object* v_q_110_; uint8_t v_inst_111_; 
v_p_107_ = lean_ctor_get(v_x_97_, 0);
v_q_108_ = lean_ctor_get(v_x_97_, 1);
v_p_109_ = lean_ctor_get(v_x_98_, 0);
v_q_110_ = lean_ctor_get(v_x_98_, 1);
v_inst_111_ = lp_FormalLean_FormalLean_instDecidableEqPropAst_decEq(v_p_107_, v_p_109_);
if (v_inst_111_ == 0)
{
return v_inst_111_;
}
else
{
v_x_97_ = v_q_108_;
v_x_98_ = v_q_110_;
goto _start;
}
}
else
{
uint8_t v___x_113_; 
v___x_113_ = 0;
return v___x_113_;
}
}
case 3:
{
if (lean_obj_tag(v_x_98_) == 3)
{
lean_object* v_p_114_; lean_object* v_q_115_; lean_object* v_p_116_; lean_object* v_q_117_; uint8_t v_inst_118_; 
v_p_114_ = lean_ctor_get(v_x_97_, 0);
v_q_115_ = lean_ctor_get(v_x_97_, 1);
v_p_116_ = lean_ctor_get(v_x_98_, 0);
v_q_117_ = lean_ctor_get(v_x_98_, 1);
v_inst_118_ = lp_FormalLean_FormalLean_instDecidableEqPropAst_decEq(v_p_114_, v_p_116_);
if (v_inst_118_ == 0)
{
return v_inst_118_;
}
else
{
v_x_97_ = v_q_115_;
v_x_98_ = v_q_117_;
goto _start;
}
}
else
{
uint8_t v___x_120_; 
v___x_120_ = 0;
return v___x_120_;
}
}
default: 
{
if (lean_obj_tag(v_x_98_) == 4)
{
lean_object* v_p_121_; lean_object* v_q_122_; lean_object* v_p_123_; lean_object* v_q_124_; uint8_t v_inst_125_; 
v_p_121_ = lean_ctor_get(v_x_97_, 0);
v_q_122_ = lean_ctor_get(v_x_97_, 1);
v_p_123_ = lean_ctor_get(v_x_98_, 0);
v_q_124_ = lean_ctor_get(v_x_98_, 1);
v_inst_125_ = lp_FormalLean_FormalLean_instDecidableEqPropAst_decEq(v_p_121_, v_p_123_);
if (v_inst_125_ == 0)
{
return v_inst_125_;
}
else
{
v_x_97_ = v_q_122_;
v_x_98_ = v_q_124_;
goto _start;
}
}
else
{
uint8_t v___x_127_; 
v___x_127_ = 0;
return v___x_127_;
}
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instDecidableEqPropAst_decEq___boxed(lean_object* v_x_128_, lean_object* v_x_129_){
_start:
{
uint8_t v_res_130_; lean_object* v_r_131_; 
v_res_130_ = lp_FormalLean_FormalLean_instDecidableEqPropAst_decEq(v_x_128_, v_x_129_);
lean_dec_ref(v_x_129_);
lean_dec_ref(v_x_128_);
v_r_131_ = lean_box(v_res_130_);
return v_r_131_;
}
}
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_instDecidableEqPropAst(lean_object* v_x_132_, lean_object* v_x_133_){
_start:
{
uint8_t v___x_134_; 
v___x_134_ = lp_FormalLean_FormalLean_instDecidableEqPropAst_decEq(v_x_132_, v_x_133_);
return v___x_134_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instDecidableEqPropAst___boxed(lean_object* v_x_135_, lean_object* v_x_136_){
_start:
{
uint8_t v_res_137_; lean_object* v_r_138_; 
v_res_137_ = lp_FormalLean_FormalLean_instDecidableEqPropAst(v_x_135_, v_x_136_);
lean_dec_ref(v_x_136_);
lean_dec_ref(v_x_135_);
v_r_138_ = lean_box(v_res_137_);
return v_r_138_;
}
}
static lean_object* _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3(void){
_start:
{
lean_object* v___x_145_; lean_object* v___x_146_; 
v___x_145_ = lean_unsigned_to_nat(2u);
v___x_146_ = lean_nat_to_int(v___x_145_);
return v___x_146_;
}
}
static lean_object* _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4(void){
_start:
{
lean_object* v___x_147_; lean_object* v___x_148_; 
v___x_147_ = lean_unsigned_to_nat(1u);
v___x_148_ = lean_nat_to_int(v___x_147_);
return v___x_148_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr(lean_object* v_x_173_, lean_object* v_prec_174_){
_start:
{
switch(lean_obj_tag(v_x_173_))
{
case 0:
{
lean_object* v_name_175_; lean_object* v___x_177_; uint8_t v_isShared_178_; uint8_t v_isSharedCheck_195_; 
v_name_175_ = lean_ctor_get(v_x_173_, 0);
v_isSharedCheck_195_ = !lean_is_exclusive(v_x_173_);
if (v_isSharedCheck_195_ == 0)
{
v___x_177_ = v_x_173_;
v_isShared_178_ = v_isSharedCheck_195_;
goto v_resetjp_176_;
}
else
{
lean_inc(v_name_175_);
lean_dec(v_x_173_);
v___x_177_ = lean_box(0);
v_isShared_178_ = v_isSharedCheck_195_;
goto v_resetjp_176_;
}
v_resetjp_176_:
{
lean_object* v___y_180_; lean_object* v___x_191_; uint8_t v___x_192_; 
v___x_191_ = lean_unsigned_to_nat(1024u);
v___x_192_ = lean_nat_dec_le(v___x_191_, v_prec_174_);
if (v___x_192_ == 0)
{
lean_object* v___x_193_; 
v___x_193_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3);
v___y_180_ = v___x_193_;
goto v___jp_179_;
}
else
{
lean_object* v___x_194_; 
v___x_194_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4);
v___y_180_ = v___x_194_;
goto v___jp_179_;
}
v___jp_179_:
{
lean_object* v___x_181_; lean_object* v___x_182_; lean_object* v___x_184_; 
v___x_181_ = ((lean_object*)(lp_FormalLean_FormalLean_instReprPropAst_repr___closed__2));
v___x_182_ = l_Nat_reprFast(v_name_175_);
if (v_isShared_178_ == 0)
{
lean_ctor_set_tag(v___x_177_, 3);
lean_ctor_set(v___x_177_, 0, v___x_182_);
v___x_184_ = v___x_177_;
goto v_reusejp_183_;
}
else
{
lean_object* v_reuseFailAlloc_190_; 
v_reuseFailAlloc_190_ = lean_alloc_ctor(3, 1, 0);
lean_ctor_set(v_reuseFailAlloc_190_, 0, v___x_182_);
v___x_184_ = v_reuseFailAlloc_190_;
goto v_reusejp_183_;
}
v_reusejp_183_:
{
lean_object* v___x_185_; lean_object* v___x_186_; uint8_t v___x_187_; lean_object* v___x_188_; lean_object* v___x_189_; 
v___x_185_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v___x_185_, 0, v___x_181_);
lean_ctor_set(v___x_185_, 1, v___x_184_);
lean_inc(v___y_180_);
v___x_186_ = lean_alloc_ctor(4, 2, 0);
lean_ctor_set(v___x_186_, 0, v___y_180_);
lean_ctor_set(v___x_186_, 1, v___x_185_);
v___x_187_ = 0;
v___x_188_ = lean_alloc_ctor(6, 1, 1);
lean_ctor_set(v___x_188_, 0, v___x_186_);
lean_ctor_set_uint8(v___x_188_, sizeof(void*)*1, v___x_187_);
v___x_189_ = l_Repr_addAppParen(v___x_188_, v_prec_174_);
return v___x_189_;
}
}
}
}
case 1:
{
lean_object* v_p_196_; lean_object* v___x_197_; lean_object* v___y_199_; uint8_t v___x_207_; 
v_p_196_ = lean_ctor_get(v_x_173_, 0);
lean_inc_ref(v_p_196_);
lean_dec_ref_known(v_x_173_, 1);
v___x_197_ = lean_unsigned_to_nat(1024u);
v___x_207_ = lean_nat_dec_le(v___x_197_, v_prec_174_);
if (v___x_207_ == 0)
{
lean_object* v___x_208_; 
v___x_208_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3);
v___y_199_ = v___x_208_;
goto v___jp_198_;
}
else
{
lean_object* v___x_209_; 
v___x_209_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4);
v___y_199_ = v___x_209_;
goto v___jp_198_;
}
v___jp_198_:
{
lean_object* v___x_200_; lean_object* v___x_201_; lean_object* v___x_202_; lean_object* v___x_203_; uint8_t v___x_204_; lean_object* v___x_205_; lean_object* v___x_206_; 
v___x_200_ = ((lean_object*)(lp_FormalLean_FormalLean_instReprPropAst_repr___closed__7));
v___x_201_ = lp_FormalLean_FormalLean_instReprPropAst_repr(v_p_196_, v___x_197_);
v___x_202_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v___x_202_, 0, v___x_200_);
lean_ctor_set(v___x_202_, 1, v___x_201_);
lean_inc(v___y_199_);
v___x_203_ = lean_alloc_ctor(4, 2, 0);
lean_ctor_set(v___x_203_, 0, v___y_199_);
lean_ctor_set(v___x_203_, 1, v___x_202_);
v___x_204_ = 0;
v___x_205_ = lean_alloc_ctor(6, 1, 1);
lean_ctor_set(v___x_205_, 0, v___x_203_);
lean_ctor_set_uint8(v___x_205_, sizeof(void*)*1, v___x_204_);
v___x_206_ = l_Repr_addAppParen(v___x_205_, v_prec_174_);
return v___x_206_;
}
}
case 2:
{
lean_object* v_p_210_; lean_object* v_q_211_; lean_object* v___x_213_; uint8_t v_isShared_214_; uint8_t v_isSharedCheck_234_; 
v_p_210_ = lean_ctor_get(v_x_173_, 0);
v_q_211_ = lean_ctor_get(v_x_173_, 1);
v_isSharedCheck_234_ = !lean_is_exclusive(v_x_173_);
if (v_isSharedCheck_234_ == 0)
{
v___x_213_ = v_x_173_;
v_isShared_214_ = v_isSharedCheck_234_;
goto v_resetjp_212_;
}
else
{
lean_inc(v_q_211_);
lean_inc(v_p_210_);
lean_dec(v_x_173_);
v___x_213_ = lean_box(0);
v_isShared_214_ = v_isSharedCheck_234_;
goto v_resetjp_212_;
}
v_resetjp_212_:
{
lean_object* v___x_215_; lean_object* v___y_217_; uint8_t v___x_231_; 
v___x_215_ = lean_unsigned_to_nat(1024u);
v___x_231_ = lean_nat_dec_le(v___x_215_, v_prec_174_);
if (v___x_231_ == 0)
{
lean_object* v___x_232_; 
v___x_232_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3);
v___y_217_ = v___x_232_;
goto v___jp_216_;
}
else
{
lean_object* v___x_233_; 
v___x_233_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4);
v___y_217_ = v___x_233_;
goto v___jp_216_;
}
v___jp_216_:
{
lean_object* v___x_218_; lean_object* v___x_219_; lean_object* v___x_220_; lean_object* v___x_222_; 
v___x_218_ = lean_box(1);
v___x_219_ = ((lean_object*)(lp_FormalLean_FormalLean_instReprPropAst_repr___closed__10));
v___x_220_ = lp_FormalLean_FormalLean_instReprPropAst_repr(v_p_210_, v___x_215_);
if (v_isShared_214_ == 0)
{
lean_ctor_set_tag(v___x_213_, 5);
lean_ctor_set(v___x_213_, 1, v___x_220_);
lean_ctor_set(v___x_213_, 0, v___x_219_);
v___x_222_ = v___x_213_;
goto v_reusejp_221_;
}
else
{
lean_object* v_reuseFailAlloc_230_; 
v_reuseFailAlloc_230_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v_reuseFailAlloc_230_, 0, v___x_219_);
lean_ctor_set(v_reuseFailAlloc_230_, 1, v___x_220_);
v___x_222_ = v_reuseFailAlloc_230_;
goto v_reusejp_221_;
}
v_reusejp_221_:
{
lean_object* v___x_223_; lean_object* v___x_224_; lean_object* v___x_225_; lean_object* v___x_226_; uint8_t v___x_227_; lean_object* v___x_228_; lean_object* v___x_229_; 
v___x_223_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v___x_223_, 0, v___x_222_);
lean_ctor_set(v___x_223_, 1, v___x_218_);
v___x_224_ = lp_FormalLean_FormalLean_instReprPropAst_repr(v_q_211_, v___x_215_);
v___x_225_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v___x_225_, 0, v___x_223_);
lean_ctor_set(v___x_225_, 1, v___x_224_);
lean_inc(v___y_217_);
v___x_226_ = lean_alloc_ctor(4, 2, 0);
lean_ctor_set(v___x_226_, 0, v___y_217_);
lean_ctor_set(v___x_226_, 1, v___x_225_);
v___x_227_ = 0;
v___x_228_ = lean_alloc_ctor(6, 1, 1);
lean_ctor_set(v___x_228_, 0, v___x_226_);
lean_ctor_set_uint8(v___x_228_, sizeof(void*)*1, v___x_227_);
v___x_229_ = l_Repr_addAppParen(v___x_228_, v_prec_174_);
return v___x_229_;
}
}
}
}
case 3:
{
lean_object* v_p_235_; lean_object* v_q_236_; lean_object* v___x_238_; uint8_t v_isShared_239_; uint8_t v_isSharedCheck_259_; 
v_p_235_ = lean_ctor_get(v_x_173_, 0);
v_q_236_ = lean_ctor_get(v_x_173_, 1);
v_isSharedCheck_259_ = !lean_is_exclusive(v_x_173_);
if (v_isSharedCheck_259_ == 0)
{
v___x_238_ = v_x_173_;
v_isShared_239_ = v_isSharedCheck_259_;
goto v_resetjp_237_;
}
else
{
lean_inc(v_q_236_);
lean_inc(v_p_235_);
lean_dec(v_x_173_);
v___x_238_ = lean_box(0);
v_isShared_239_ = v_isSharedCheck_259_;
goto v_resetjp_237_;
}
v_resetjp_237_:
{
lean_object* v___x_240_; lean_object* v___y_242_; uint8_t v___x_256_; 
v___x_240_ = lean_unsigned_to_nat(1024u);
v___x_256_ = lean_nat_dec_le(v___x_240_, v_prec_174_);
if (v___x_256_ == 0)
{
lean_object* v___x_257_; 
v___x_257_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3);
v___y_242_ = v___x_257_;
goto v___jp_241_;
}
else
{
lean_object* v___x_258_; 
v___x_258_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4);
v___y_242_ = v___x_258_;
goto v___jp_241_;
}
v___jp_241_:
{
lean_object* v___x_243_; lean_object* v___x_244_; lean_object* v___x_245_; lean_object* v___x_247_; 
v___x_243_ = lean_box(1);
v___x_244_ = ((lean_object*)(lp_FormalLean_FormalLean_instReprPropAst_repr___closed__13));
v___x_245_ = lp_FormalLean_FormalLean_instReprPropAst_repr(v_p_235_, v___x_240_);
if (v_isShared_239_ == 0)
{
lean_ctor_set_tag(v___x_238_, 5);
lean_ctor_set(v___x_238_, 1, v___x_245_);
lean_ctor_set(v___x_238_, 0, v___x_244_);
v___x_247_ = v___x_238_;
goto v_reusejp_246_;
}
else
{
lean_object* v_reuseFailAlloc_255_; 
v_reuseFailAlloc_255_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v_reuseFailAlloc_255_, 0, v___x_244_);
lean_ctor_set(v_reuseFailAlloc_255_, 1, v___x_245_);
v___x_247_ = v_reuseFailAlloc_255_;
goto v_reusejp_246_;
}
v_reusejp_246_:
{
lean_object* v___x_248_; lean_object* v___x_249_; lean_object* v___x_250_; lean_object* v___x_251_; uint8_t v___x_252_; lean_object* v___x_253_; lean_object* v___x_254_; 
v___x_248_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v___x_248_, 0, v___x_247_);
lean_ctor_set(v___x_248_, 1, v___x_243_);
v___x_249_ = lp_FormalLean_FormalLean_instReprPropAst_repr(v_q_236_, v___x_240_);
v___x_250_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v___x_250_, 0, v___x_248_);
lean_ctor_set(v___x_250_, 1, v___x_249_);
lean_inc(v___y_242_);
v___x_251_ = lean_alloc_ctor(4, 2, 0);
lean_ctor_set(v___x_251_, 0, v___y_242_);
lean_ctor_set(v___x_251_, 1, v___x_250_);
v___x_252_ = 0;
v___x_253_ = lean_alloc_ctor(6, 1, 1);
lean_ctor_set(v___x_253_, 0, v___x_251_);
lean_ctor_set_uint8(v___x_253_, sizeof(void*)*1, v___x_252_);
v___x_254_ = l_Repr_addAppParen(v___x_253_, v_prec_174_);
return v___x_254_;
}
}
}
}
default: 
{
lean_object* v_p_260_; lean_object* v_q_261_; lean_object* v___x_263_; uint8_t v_isShared_264_; uint8_t v_isSharedCheck_284_; 
v_p_260_ = lean_ctor_get(v_x_173_, 0);
v_q_261_ = lean_ctor_get(v_x_173_, 1);
v_isSharedCheck_284_ = !lean_is_exclusive(v_x_173_);
if (v_isSharedCheck_284_ == 0)
{
v___x_263_ = v_x_173_;
v_isShared_264_ = v_isSharedCheck_284_;
goto v_resetjp_262_;
}
else
{
lean_inc(v_q_261_);
lean_inc(v_p_260_);
lean_dec(v_x_173_);
v___x_263_ = lean_box(0);
v_isShared_264_ = v_isSharedCheck_284_;
goto v_resetjp_262_;
}
v_resetjp_262_:
{
lean_object* v___x_265_; lean_object* v___y_267_; uint8_t v___x_281_; 
v___x_265_ = lean_unsigned_to_nat(1024u);
v___x_281_ = lean_nat_dec_le(v___x_265_, v_prec_174_);
if (v___x_281_ == 0)
{
lean_object* v___x_282_; 
v___x_282_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3);
v___y_267_ = v___x_282_;
goto v___jp_266_;
}
else
{
lean_object* v___x_283_; 
v___x_283_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4);
v___y_267_ = v___x_283_;
goto v___jp_266_;
}
v___jp_266_:
{
lean_object* v___x_268_; lean_object* v___x_269_; lean_object* v___x_270_; lean_object* v___x_272_; 
v___x_268_ = lean_box(1);
v___x_269_ = ((lean_object*)(lp_FormalLean_FormalLean_instReprPropAst_repr___closed__16));
v___x_270_ = lp_FormalLean_FormalLean_instReprPropAst_repr(v_p_260_, v___x_265_);
if (v_isShared_264_ == 0)
{
lean_ctor_set_tag(v___x_263_, 5);
lean_ctor_set(v___x_263_, 1, v___x_270_);
lean_ctor_set(v___x_263_, 0, v___x_269_);
v___x_272_ = v___x_263_;
goto v_reusejp_271_;
}
else
{
lean_object* v_reuseFailAlloc_280_; 
v_reuseFailAlloc_280_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v_reuseFailAlloc_280_, 0, v___x_269_);
lean_ctor_set(v_reuseFailAlloc_280_, 1, v___x_270_);
v___x_272_ = v_reuseFailAlloc_280_;
goto v_reusejp_271_;
}
v_reusejp_271_:
{
lean_object* v___x_273_; lean_object* v___x_274_; lean_object* v___x_275_; lean_object* v___x_276_; uint8_t v___x_277_; lean_object* v___x_278_; lean_object* v___x_279_; 
v___x_273_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v___x_273_, 0, v___x_272_);
lean_ctor_set(v___x_273_, 1, v___x_268_);
v___x_274_ = lp_FormalLean_FormalLean_instReprPropAst_repr(v_q_261_, v___x_265_);
v___x_275_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v___x_275_, 0, v___x_273_);
lean_ctor_set(v___x_275_, 1, v___x_274_);
lean_inc(v___y_267_);
v___x_276_ = lean_alloc_ctor(4, 2, 0);
lean_ctor_set(v___x_276_, 0, v___y_267_);
lean_ctor_set(v___x_276_, 1, v___x_275_);
v___x_277_ = 0;
v___x_278_ = lean_alloc_ctor(6, 1, 1);
lean_ctor_set(v___x_278_, 0, v___x_276_);
lean_ctor_set_uint8(v___x_278_, sizeof(void*)*1, v___x_277_);
v___x_279_ = l_Repr_addAppParen(v___x_278_, v_prec_174_);
return v___x_279_;
}
}
}
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr___boxed(lean_object* v_x_285_, lean_object* v_prec_286_){
_start:
{
lean_object* v_res_287_; 
v_res_287_ = lp_FormalLean_FormalLean_instReprPropAst_repr(v_x_285_, v_prec_286_);
lean_dec(v_prec_286_);
return v_res_287_;
}
}
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_evalAst(lean_object* v_env_290_, lean_object* v_x_291_){
_start:
{
uint8_t v___y_293_; 
switch(lean_obj_tag(v_x_291_))
{
case 0:
{
lean_object* v_name_296_; lean_object* v___x_297_; uint8_t v___x_298_; 
v_name_296_ = lean_ctor_get(v_x_291_, 0);
lean_inc(v_name_296_);
lean_dec_ref_known(v_x_291_, 1);
v___x_297_ = lean_apply_1(v_env_290_, v_name_296_);
v___x_298_ = lean_unbox(v___x_297_);
return v___x_298_;
}
case 1:
{
lean_object* v_p_299_; uint8_t v___x_300_; 
v_p_299_ = lean_ctor_get(v_x_291_, 0);
lean_inc_ref(v_p_299_);
lean_dec_ref_known(v_x_291_, 1);
v___x_300_ = lp_FormalLean_FormalLean_evalAst(v_env_290_, v_p_299_);
if (v___x_300_ == 0)
{
uint8_t v___x_301_; 
v___x_301_ = 1;
return v___x_301_;
}
else
{
uint8_t v___x_302_; 
v___x_302_ = 0;
return v___x_302_;
}
}
case 2:
{
lean_object* v_p_303_; lean_object* v_q_304_; uint8_t v___x_305_; 
v_p_303_ = lean_ctor_get(v_x_291_, 0);
lean_inc_ref(v_p_303_);
v_q_304_ = lean_ctor_get(v_x_291_, 1);
lean_inc_ref(v_q_304_);
lean_dec_ref_known(v_x_291_, 2);
lean_inc_ref(v_env_290_);
v___x_305_ = lp_FormalLean_FormalLean_evalAst(v_env_290_, v_p_303_);
if (v___x_305_ == 0)
{
lean_dec_ref(v_q_304_);
lean_dec_ref(v_env_290_);
return v___x_305_;
}
else
{
v_x_291_ = v_q_304_;
goto _start;
}
}
case 3:
{
lean_object* v_p_307_; lean_object* v_q_308_; uint8_t v___x_309_; 
v_p_307_ = lean_ctor_get(v_x_291_, 0);
lean_inc_ref(v_p_307_);
v_q_308_ = lean_ctor_get(v_x_291_, 1);
lean_inc_ref(v_q_308_);
lean_dec_ref_known(v_x_291_, 2);
lean_inc_ref(v_env_290_);
v___x_309_ = lp_FormalLean_FormalLean_evalAst(v_env_290_, v_p_307_);
if (v___x_309_ == 0)
{
v_x_291_ = v_q_308_;
goto _start;
}
else
{
lean_dec_ref(v_q_308_);
lean_dec_ref(v_env_290_);
return v___x_309_;
}
}
default: 
{
lean_object* v_p_311_; lean_object* v_q_312_; uint8_t v___x_313_; uint8_t v___x_314_; 
v_p_311_ = lean_ctor_get(v_x_291_, 0);
lean_inc_ref(v_p_311_);
v_q_312_ = lean_ctor_get(v_x_291_, 1);
lean_inc_ref(v_q_312_);
lean_dec_ref_known(v_x_291_, 2);
lean_inc_ref(v_env_290_);
v___x_313_ = lp_FormalLean_FormalLean_evalAst(v_env_290_, v_p_311_);
v___x_314_ = lp_FormalLean_FormalLean_evalAst(v_env_290_, v_q_312_);
if (v___x_313_ == 0)
{
if (v___x_314_ == 0)
{
return v___x_314_;
}
else
{
v___y_293_ = v___x_313_;
goto v___jp_292_;
}
}
else
{
v___y_293_ = v___x_314_;
goto v___jp_292_;
}
}
}
v___jp_292_:
{
if (v___y_293_ == 0)
{
uint8_t v___x_294_; 
v___x_294_ = 1;
return v___x_294_;
}
else
{
uint8_t v___x_295_; 
v___x_295_ = 0;
return v___x_295_;
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_evalAst___boxed(lean_object* v_env_315_, lean_object* v_x_316_){
_start:
{
uint8_t v_res_317_; lean_object* v_r_318_; 
v_res_317_ = lp_FormalLean_FormalLean_evalAst(v_env_315_, v_x_316_);
v_r_318_ = lean_box(v_res_317_);
return v_r_318_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_instReprPropAst_repr_match__1_splitter___redArg(lean_object* v_x_319_, lean_object* v_h__1_320_, lean_object* v_h__2_321_, lean_object* v_h__3_322_, lean_object* v_h__4_323_, lean_object* v_h__5_324_){
_start:
{
switch(lean_obj_tag(v_x_319_))
{
case 0:
{
lean_object* v_name_325_; lean_object* v___x_326_; 
lean_dec(v_h__5_324_);
lean_dec(v_h__4_323_);
lean_dec(v_h__3_322_);
lean_dec(v_h__2_321_);
v_name_325_ = lean_ctor_get(v_x_319_, 0);
lean_inc(v_name_325_);
lean_dec_ref_known(v_x_319_, 1);
v___x_326_ = lean_apply_1(v_h__1_320_, v_name_325_);
return v___x_326_;
}
case 1:
{
lean_object* v_p_327_; lean_object* v___x_328_; 
lean_dec(v_h__5_324_);
lean_dec(v_h__4_323_);
lean_dec(v_h__3_322_);
lean_dec(v_h__1_320_);
v_p_327_ = lean_ctor_get(v_x_319_, 0);
lean_inc_ref(v_p_327_);
lean_dec_ref_known(v_x_319_, 1);
v___x_328_ = lean_apply_1(v_h__2_321_, v_p_327_);
return v___x_328_;
}
case 2:
{
lean_object* v_p_329_; lean_object* v_q_330_; lean_object* v___x_331_; 
lean_dec(v_h__5_324_);
lean_dec(v_h__4_323_);
lean_dec(v_h__2_321_);
lean_dec(v_h__1_320_);
v_p_329_ = lean_ctor_get(v_x_319_, 0);
lean_inc_ref(v_p_329_);
v_q_330_ = lean_ctor_get(v_x_319_, 1);
lean_inc_ref(v_q_330_);
lean_dec_ref_known(v_x_319_, 2);
v___x_331_ = lean_apply_2(v_h__3_322_, v_p_329_, v_q_330_);
return v___x_331_;
}
case 3:
{
lean_object* v_p_332_; lean_object* v_q_333_; lean_object* v___x_334_; 
lean_dec(v_h__5_324_);
lean_dec(v_h__3_322_);
lean_dec(v_h__2_321_);
lean_dec(v_h__1_320_);
v_p_332_ = lean_ctor_get(v_x_319_, 0);
lean_inc_ref(v_p_332_);
v_q_333_ = lean_ctor_get(v_x_319_, 1);
lean_inc_ref(v_q_333_);
lean_dec_ref_known(v_x_319_, 2);
v___x_334_ = lean_apply_2(v_h__4_323_, v_p_332_, v_q_333_);
return v___x_334_;
}
default: 
{
lean_object* v_p_335_; lean_object* v_q_336_; lean_object* v___x_337_; 
lean_dec(v_h__4_323_);
lean_dec(v_h__3_322_);
lean_dec(v_h__2_321_);
lean_dec(v_h__1_320_);
v_p_335_ = lean_ctor_get(v_x_319_, 0);
lean_inc_ref(v_p_335_);
v_q_336_ = lean_ctor_get(v_x_319_, 1);
lean_inc_ref(v_q_336_);
lean_dec_ref_known(v_x_319_, 2);
v___x_337_ = lean_apply_2(v_h__5_324_, v_p_335_, v_q_336_);
return v___x_337_;
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_instReprPropAst_repr_match__1_splitter(lean_object* v_motive_338_, lean_object* v_x_339_, lean_object* v_h__1_340_, lean_object* v_h__2_341_, lean_object* v_h__3_342_, lean_object* v_h__4_343_, lean_object* v_h__5_344_){
_start:
{
switch(lean_obj_tag(v_x_339_))
{
case 0:
{
lean_object* v_name_345_; lean_object* v___x_346_; 
lean_dec(v_h__5_344_);
lean_dec(v_h__4_343_);
lean_dec(v_h__3_342_);
lean_dec(v_h__2_341_);
v_name_345_ = lean_ctor_get(v_x_339_, 0);
lean_inc(v_name_345_);
lean_dec_ref_known(v_x_339_, 1);
v___x_346_ = lean_apply_1(v_h__1_340_, v_name_345_);
return v___x_346_;
}
case 1:
{
lean_object* v_p_347_; lean_object* v___x_348_; 
lean_dec(v_h__5_344_);
lean_dec(v_h__4_343_);
lean_dec(v_h__3_342_);
lean_dec(v_h__1_340_);
v_p_347_ = lean_ctor_get(v_x_339_, 0);
lean_inc_ref(v_p_347_);
lean_dec_ref_known(v_x_339_, 1);
v___x_348_ = lean_apply_1(v_h__2_341_, v_p_347_);
return v___x_348_;
}
case 2:
{
lean_object* v_p_349_; lean_object* v_q_350_; lean_object* v___x_351_; 
lean_dec(v_h__5_344_);
lean_dec(v_h__4_343_);
lean_dec(v_h__2_341_);
lean_dec(v_h__1_340_);
v_p_349_ = lean_ctor_get(v_x_339_, 0);
lean_inc_ref(v_p_349_);
v_q_350_ = lean_ctor_get(v_x_339_, 1);
lean_inc_ref(v_q_350_);
lean_dec_ref_known(v_x_339_, 2);
v___x_351_ = lean_apply_2(v_h__3_342_, v_p_349_, v_q_350_);
return v___x_351_;
}
case 3:
{
lean_object* v_p_352_; lean_object* v_q_353_; lean_object* v___x_354_; 
lean_dec(v_h__5_344_);
lean_dec(v_h__3_342_);
lean_dec(v_h__2_341_);
lean_dec(v_h__1_340_);
v_p_352_ = lean_ctor_get(v_x_339_, 0);
lean_inc_ref(v_p_352_);
v_q_353_ = lean_ctor_get(v_x_339_, 1);
lean_inc_ref(v_q_353_);
lean_dec_ref_known(v_x_339_, 2);
v___x_354_ = lean_apply_2(v_h__4_343_, v_p_352_, v_q_353_);
return v___x_354_;
}
default: 
{
lean_object* v_p_355_; lean_object* v_q_356_; lean_object* v___x_357_; 
lean_dec(v_h__4_343_);
lean_dec(v_h__3_342_);
lean_dec(v_h__2_341_);
lean_dec(v_h__1_340_);
v_p_355_ = lean_ctor_get(v_x_339_, 0);
lean_inc_ref(v_p_355_);
v_q_356_ = lean_ctor_get(v_x_339_, 1);
lean_inc_ref(v_q_356_);
lean_dec_ref_known(v_x_339_, 2);
v___x_357_ = lean_apply_2(v_h__5_344_, v_p_355_, v_q_356_);
return v___x_357_;
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_ctorIdx(uint8_t v_x_358_){
_start:
{
switch(v_x_358_)
{
case 0:
{
lean_object* v___x_359_; 
v___x_359_ = lean_unsigned_to_nat(0u);
return v___x_359_;
}
case 1:
{
lean_object* v___x_360_; 
v___x_360_ = lean_unsigned_to_nat(1u);
return v___x_360_;
}
case 2:
{
lean_object* v___x_361_; 
v___x_361_ = lean_unsigned_to_nat(2u);
return v___x_361_;
}
default: 
{
lean_object* v___x_362_; 
v___x_362_ = lean_unsigned_to_nat(3u);
return v___x_362_;
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_ctorIdx___boxed(lean_object* v_x_363_){
_start:
{
uint8_t v_x_boxed_364_; lean_object* v_res_365_; 
v_x_boxed_364_ = lean_unbox(v_x_363_);
v_res_365_ = lp_FormalLean_FormalLean_BraidGen_ctorIdx(v_x_boxed_364_);
return v_res_365_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_toCtorIdx(uint8_t v_x_366_){
_start:
{
lean_object* v___x_367_; 
v___x_367_ = lp_FormalLean_FormalLean_BraidGen_ctorIdx(v_x_366_);
return v___x_367_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_toCtorIdx___boxed(lean_object* v_x_368_){
_start:
{
uint8_t v_x_4__boxed_369_; lean_object* v_res_370_; 
v_x_4__boxed_369_ = lean_unbox(v_x_368_);
v_res_370_ = lp_FormalLean_FormalLean_BraidGen_toCtorIdx(v_x_4__boxed_369_);
return v_res_370_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_ctorElim___redArg(lean_object* v_k_371_){
_start:
{
lean_inc(v_k_371_);
return v_k_371_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_ctorElim___redArg___boxed(lean_object* v_k_372_){
_start:
{
lean_object* v_res_373_; 
v_res_373_ = lp_FormalLean_FormalLean_BraidGen_ctorElim___redArg(v_k_372_);
lean_dec(v_k_372_);
return v_res_373_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_ctorElim(lean_object* v_motive_374_, lean_object* v_ctorIdx_375_, uint8_t v_t_376_, lean_object* v_h_377_, lean_object* v_k_378_){
_start:
{
lean_inc(v_k_378_);
return v_k_378_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_ctorElim___boxed(lean_object* v_motive_379_, lean_object* v_ctorIdx_380_, lean_object* v_t_381_, lean_object* v_h_382_, lean_object* v_k_383_){
_start:
{
uint8_t v_t_boxed_384_; lean_object* v_res_385_; 
v_t_boxed_384_ = lean_unbox(v_t_381_);
v_res_385_ = lp_FormalLean_FormalLean_BraidGen_ctorElim(v_motive_379_, v_ctorIdx_380_, v_t_boxed_384_, v_h_382_, v_k_383_);
lean_dec(v_k_383_);
lean_dec(v_ctorIdx_380_);
return v_res_385_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma1_elim___redArg(lean_object* v_Sigma1_386_){
_start:
{
lean_inc(v_Sigma1_386_);
return v_Sigma1_386_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma1_elim___redArg___boxed(lean_object* v_Sigma1_387_){
_start:
{
lean_object* v_res_388_; 
v_res_388_ = lp_FormalLean_FormalLean_BraidGen_Sigma1_elim___redArg(v_Sigma1_387_);
lean_dec(v_Sigma1_387_);
return v_res_388_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma1_elim(lean_object* v_motive_389_, uint8_t v_t_390_, lean_object* v_h_391_, lean_object* v_Sigma1_392_){
_start:
{
lean_inc(v_Sigma1_392_);
return v_Sigma1_392_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma1_elim___boxed(lean_object* v_motive_393_, lean_object* v_t_394_, lean_object* v_h_395_, lean_object* v_Sigma1_396_){
_start:
{
uint8_t v_t_boxed_397_; lean_object* v_res_398_; 
v_t_boxed_397_ = lean_unbox(v_t_394_);
v_res_398_ = lp_FormalLean_FormalLean_BraidGen_Sigma1_elim(v_motive_393_, v_t_boxed_397_, v_h_395_, v_Sigma1_396_);
lean_dec(v_Sigma1_396_);
return v_res_398_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma2_elim___redArg(lean_object* v_Sigma2_399_){
_start:
{
lean_inc(v_Sigma2_399_);
return v_Sigma2_399_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma2_elim___redArg___boxed(lean_object* v_Sigma2_400_){
_start:
{
lean_object* v_res_401_; 
v_res_401_ = lp_FormalLean_FormalLean_BraidGen_Sigma2_elim___redArg(v_Sigma2_400_);
lean_dec(v_Sigma2_400_);
return v_res_401_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma2_elim(lean_object* v_motive_402_, uint8_t v_t_403_, lean_object* v_h_404_, lean_object* v_Sigma2_405_){
_start:
{
lean_inc(v_Sigma2_405_);
return v_Sigma2_405_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma2_elim___boxed(lean_object* v_motive_406_, lean_object* v_t_407_, lean_object* v_h_408_, lean_object* v_Sigma2_409_){
_start:
{
uint8_t v_t_boxed_410_; lean_object* v_res_411_; 
v_t_boxed_410_ = lean_unbox(v_t_407_);
v_res_411_ = lp_FormalLean_FormalLean_BraidGen_Sigma2_elim(v_motive_406_, v_t_boxed_410_, v_h_408_, v_Sigma2_409_);
lean_dec(v_Sigma2_409_);
return v_res_411_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma1Inv_elim___redArg(lean_object* v_Sigma1Inv_412_){
_start:
{
lean_inc(v_Sigma1Inv_412_);
return v_Sigma1Inv_412_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma1Inv_elim___redArg___boxed(lean_object* v_Sigma1Inv_413_){
_start:
{
lean_object* v_res_414_; 
v_res_414_ = lp_FormalLean_FormalLean_BraidGen_Sigma1Inv_elim___redArg(v_Sigma1Inv_413_);
lean_dec(v_Sigma1Inv_413_);
return v_res_414_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma1Inv_elim(lean_object* v_motive_415_, uint8_t v_t_416_, lean_object* v_h_417_, lean_object* v_Sigma1Inv_418_){
_start:
{
lean_inc(v_Sigma1Inv_418_);
return v_Sigma1Inv_418_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma1Inv_elim___boxed(lean_object* v_motive_419_, lean_object* v_t_420_, lean_object* v_h_421_, lean_object* v_Sigma1Inv_422_){
_start:
{
uint8_t v_t_boxed_423_; lean_object* v_res_424_; 
v_t_boxed_423_ = lean_unbox(v_t_420_);
v_res_424_ = lp_FormalLean_FormalLean_BraidGen_Sigma1Inv_elim(v_motive_419_, v_t_boxed_423_, v_h_421_, v_Sigma1Inv_422_);
lean_dec(v_Sigma1Inv_422_);
return v_res_424_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma2Inv_elim___redArg(lean_object* v_Sigma2Inv_425_){
_start:
{
lean_inc(v_Sigma2Inv_425_);
return v_Sigma2Inv_425_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma2Inv_elim___redArg___boxed(lean_object* v_Sigma2Inv_426_){
_start:
{
lean_object* v_res_427_; 
v_res_427_ = lp_FormalLean_FormalLean_BraidGen_Sigma2Inv_elim___redArg(v_Sigma2Inv_426_);
lean_dec(v_Sigma2Inv_426_);
return v_res_427_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma2Inv_elim(lean_object* v_motive_428_, uint8_t v_t_429_, lean_object* v_h_430_, lean_object* v_Sigma2Inv_431_){
_start:
{
lean_inc(v_Sigma2Inv_431_);
return v_Sigma2Inv_431_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma2Inv_elim___boxed(lean_object* v_motive_432_, lean_object* v_t_433_, lean_object* v_h_434_, lean_object* v_Sigma2Inv_435_){
_start:
{
uint8_t v_t_boxed_436_; lean_object* v_res_437_; 
v_t_boxed_436_ = lean_unbox(v_t_433_);
v_res_437_ = lp_FormalLean_FormalLean_BraidGen_Sigma2Inv_elim(v_motive_432_, v_t_boxed_436_, v_h_434_, v_Sigma2Inv_435_);
lean_dec(v_Sigma2Inv_435_);
return v_res_437_;
}
}
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_BraidGen_ofNat(lean_object* v_n_438_){
_start:
{
lean_object* v___x_439_; uint8_t v___x_440_; 
v___x_439_ = lean_unsigned_to_nat(1u);
v___x_440_ = lean_nat_dec_le(v_n_438_, v___x_439_);
if (v___x_440_ == 0)
{
lean_object* v___x_441_; uint8_t v___x_442_; 
v___x_441_ = lean_unsigned_to_nat(2u);
v___x_442_ = lean_nat_dec_le(v_n_438_, v___x_441_);
if (v___x_442_ == 0)
{
uint8_t v___x_443_; 
v___x_443_ = 3;
return v___x_443_;
}
else
{
uint8_t v___x_444_; 
v___x_444_ = 2;
return v___x_444_;
}
}
else
{
lean_object* v___x_445_; uint8_t v___x_446_; 
v___x_445_ = lean_unsigned_to_nat(0u);
v___x_446_ = lean_nat_dec_le(v_n_438_, v___x_445_);
if (v___x_446_ == 0)
{
uint8_t v___x_447_; 
v___x_447_ = 1;
return v___x_447_;
}
else
{
uint8_t v___x_448_; 
v___x_448_ = 0;
return v___x_448_;
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_ofNat___boxed(lean_object* v_n_449_){
_start:
{
uint8_t v_res_450_; lean_object* v_r_451_; 
v_res_450_ = lp_FormalLean_FormalLean_BraidGen_ofNat(v_n_449_);
lean_dec(v_n_449_);
v_r_451_ = lean_box(v_res_450_);
return v_r_451_;
}
}
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_instDecidableEqBraidGen(uint8_t v_x_452_, uint8_t v_y_453_){
_start:
{
lean_object* v___x_454_; lean_object* v___x_455_; uint8_t v___x_456_; 
v___x_454_ = lp_FormalLean_FormalLean_BraidGen_ctorIdx(v_x_452_);
v___x_455_ = lp_FormalLean_FormalLean_BraidGen_ctorIdx(v_y_453_);
v___x_456_ = lean_nat_dec_eq(v___x_454_, v___x_455_);
lean_dec(v___x_455_);
lean_dec(v___x_454_);
return v___x_456_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instDecidableEqBraidGen___boxed(lean_object* v_x_457_, lean_object* v_y_458_){
_start:
{
uint8_t v_x_13__boxed_459_; uint8_t v_y_14__boxed_460_; uint8_t v_res_461_; lean_object* v_r_462_; 
v_x_13__boxed_459_ = lean_unbox(v_x_457_);
v_y_14__boxed_460_ = lean_unbox(v_y_458_);
v_res_461_ = lp_FormalLean_FormalLean_instDecidableEqBraidGen(v_x_13__boxed_459_, v_y_14__boxed_460_);
v_r_462_ = lean_box(v_res_461_);
return v_r_462_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instReprBraidGen_repr(uint8_t v_x_475_, lean_object* v_prec_476_){
_start:
{
lean_object* v___y_478_; lean_object* v___y_485_; lean_object* v___y_492_; lean_object* v___y_499_; 
switch(v_x_475_)
{
case 0:
{
lean_object* v___x_505_; uint8_t v___x_506_; 
v___x_505_ = lean_unsigned_to_nat(1024u);
v___x_506_ = lean_nat_dec_le(v___x_505_, v_prec_476_);
if (v___x_506_ == 0)
{
lean_object* v___x_507_; 
v___x_507_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3);
v___y_478_ = v___x_507_;
goto v___jp_477_;
}
else
{
lean_object* v___x_508_; 
v___x_508_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4);
v___y_478_ = v___x_508_;
goto v___jp_477_;
}
}
case 1:
{
lean_object* v___x_509_; uint8_t v___x_510_; 
v___x_509_ = lean_unsigned_to_nat(1024u);
v___x_510_ = lean_nat_dec_le(v___x_509_, v_prec_476_);
if (v___x_510_ == 0)
{
lean_object* v___x_511_; 
v___x_511_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3);
v___y_485_ = v___x_511_;
goto v___jp_484_;
}
else
{
lean_object* v___x_512_; 
v___x_512_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4);
v___y_485_ = v___x_512_;
goto v___jp_484_;
}
}
case 2:
{
lean_object* v___x_513_; uint8_t v___x_514_; 
v___x_513_ = lean_unsigned_to_nat(1024u);
v___x_514_ = lean_nat_dec_le(v___x_513_, v_prec_476_);
if (v___x_514_ == 0)
{
lean_object* v___x_515_; 
v___x_515_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3);
v___y_492_ = v___x_515_;
goto v___jp_491_;
}
else
{
lean_object* v___x_516_; 
v___x_516_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4);
v___y_492_ = v___x_516_;
goto v___jp_491_;
}
}
default: 
{
lean_object* v___x_517_; uint8_t v___x_518_; 
v___x_517_ = lean_unsigned_to_nat(1024u);
v___x_518_ = lean_nat_dec_le(v___x_517_, v_prec_476_);
if (v___x_518_ == 0)
{
lean_object* v___x_519_; 
v___x_519_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3);
v___y_499_ = v___x_519_;
goto v___jp_498_;
}
else
{
lean_object* v___x_520_; 
v___x_520_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4);
v___y_499_ = v___x_520_;
goto v___jp_498_;
}
}
}
v___jp_477_:
{
lean_object* v___x_479_; lean_object* v___x_480_; uint8_t v___x_481_; lean_object* v___x_482_; lean_object* v___x_483_; 
v___x_479_ = ((lean_object*)(lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__1));
lean_inc(v___y_478_);
v___x_480_ = lean_alloc_ctor(4, 2, 0);
lean_ctor_set(v___x_480_, 0, v___y_478_);
lean_ctor_set(v___x_480_, 1, v___x_479_);
v___x_481_ = 0;
v___x_482_ = lean_alloc_ctor(6, 1, 1);
lean_ctor_set(v___x_482_, 0, v___x_480_);
lean_ctor_set_uint8(v___x_482_, sizeof(void*)*1, v___x_481_);
v___x_483_ = l_Repr_addAppParen(v___x_482_, v_prec_476_);
return v___x_483_;
}
v___jp_484_:
{
lean_object* v___x_486_; lean_object* v___x_487_; uint8_t v___x_488_; lean_object* v___x_489_; lean_object* v___x_490_; 
v___x_486_ = ((lean_object*)(lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__3));
lean_inc(v___y_485_);
v___x_487_ = lean_alloc_ctor(4, 2, 0);
lean_ctor_set(v___x_487_, 0, v___y_485_);
lean_ctor_set(v___x_487_, 1, v___x_486_);
v___x_488_ = 0;
v___x_489_ = lean_alloc_ctor(6, 1, 1);
lean_ctor_set(v___x_489_, 0, v___x_487_);
lean_ctor_set_uint8(v___x_489_, sizeof(void*)*1, v___x_488_);
v___x_490_ = l_Repr_addAppParen(v___x_489_, v_prec_476_);
return v___x_490_;
}
v___jp_491_:
{
lean_object* v___x_493_; lean_object* v___x_494_; uint8_t v___x_495_; lean_object* v___x_496_; lean_object* v___x_497_; 
v___x_493_ = ((lean_object*)(lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__5));
lean_inc(v___y_492_);
v___x_494_ = lean_alloc_ctor(4, 2, 0);
lean_ctor_set(v___x_494_, 0, v___y_492_);
lean_ctor_set(v___x_494_, 1, v___x_493_);
v___x_495_ = 0;
v___x_496_ = lean_alloc_ctor(6, 1, 1);
lean_ctor_set(v___x_496_, 0, v___x_494_);
lean_ctor_set_uint8(v___x_496_, sizeof(void*)*1, v___x_495_);
v___x_497_ = l_Repr_addAppParen(v___x_496_, v_prec_476_);
return v___x_497_;
}
v___jp_498_:
{
lean_object* v___x_500_; lean_object* v___x_501_; uint8_t v___x_502_; lean_object* v___x_503_; lean_object* v___x_504_; 
v___x_500_ = ((lean_object*)(lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__7));
lean_inc(v___y_499_);
v___x_501_ = lean_alloc_ctor(4, 2, 0);
lean_ctor_set(v___x_501_, 0, v___y_499_);
lean_ctor_set(v___x_501_, 1, v___x_500_);
v___x_502_ = 0;
v___x_503_ = lean_alloc_ctor(6, 1, 1);
lean_ctor_set(v___x_503_, 0, v___x_501_);
lean_ctor_set_uint8(v___x_503_, sizeof(void*)*1, v___x_502_);
v___x_504_ = l_Repr_addAppParen(v___x_503_, v_prec_476_);
return v___x_504_;
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instReprBraidGen_repr___boxed(lean_object* v_x_521_, lean_object* v_prec_522_){
_start:
{
uint8_t v_x_229__boxed_523_; lean_object* v_res_524_; 
v_x_229__boxed_523_ = lean_unbox(v_x_521_);
v_res_524_ = lp_FormalLean_FormalLean_instReprBraidGen_repr(v_x_229__boxed_523_, v_prec_522_);
lean_dec(v_prec_522_);
return v_res_524_;
}
}
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_instBEqBraidGen_beq(uint8_t v_x_527_, uint8_t v_y_528_){
_start:
{
lean_object* v___x_529_; lean_object* v___x_530_; uint8_t v___x_531_; 
v___x_529_ = lp_FormalLean_FormalLean_BraidGen_ctorIdx(v_x_527_);
v___x_530_ = lp_FormalLean_FormalLean_BraidGen_ctorIdx(v_y_528_);
v___x_531_ = lean_nat_dec_eq(v___x_529_, v___x_530_);
lean_dec(v___x_530_);
lean_dec(v___x_529_);
return v___x_531_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instBEqBraidGen_beq___boxed(lean_object* v_x_532_, lean_object* v_y_533_){
_start:
{
uint8_t v_x_17__boxed_534_; uint8_t v_y_18__boxed_535_; uint8_t v_res_536_; lean_object* v_r_537_; 
v_x_17__boxed_534_ = lean_unbox(v_x_532_);
v_y_18__boxed_535_ = lean_unbox(v_y_533_);
v_res_536_ = lp_FormalLean_FormalLean_instBEqBraidGen_beq(v_x_17__boxed_534_, v_y_18__boxed_535_);
v_r_537_ = lean_box(v_res_536_);
return v_r_537_;
}
}
LEAN_EXPORT uint8_t lp_FormalLean_List_beq___at___00FormalLean_isYangBaxterPair_spec__0(lean_object* v_x_540_, lean_object* v_x_541_){
_start:
{
if (lean_obj_tag(v_x_540_) == 0)
{
if (lean_obj_tag(v_x_541_) == 0)
{
uint8_t v___x_542_; 
v___x_542_ = 1;
return v___x_542_;
}
else
{
uint8_t v___x_543_; 
v___x_543_ = 0;
return v___x_543_;
}
}
else
{
if (lean_obj_tag(v_x_541_) == 0)
{
uint8_t v___x_544_; 
v___x_544_ = 0;
return v___x_544_;
}
else
{
lean_object* v_head_545_; lean_object* v_tail_546_; lean_object* v_head_547_; lean_object* v_tail_548_; uint8_t v___x_549_; uint8_t v___x_550_; uint8_t v___x_551_; 
v_head_545_ = lean_ctor_get(v_x_540_, 0);
v_tail_546_ = lean_ctor_get(v_x_540_, 1);
v_head_547_ = lean_ctor_get(v_x_541_, 0);
v_tail_548_ = lean_ctor_get(v_x_541_, 1);
v___x_549_ = lean_unbox(v_head_545_);
v___x_550_ = lean_unbox(v_head_547_);
v___x_551_ = lp_FormalLean_FormalLean_instBEqBraidGen_beq(v___x_549_, v___x_550_);
if (v___x_551_ == 0)
{
return v___x_551_;
}
else
{
v_x_540_ = v_tail_546_;
v_x_541_ = v_tail_548_;
goto _start;
}
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_List_beq___at___00FormalLean_isYangBaxterPair_spec__0___boxed(lean_object* v_x_553_, lean_object* v_x_554_){
_start:
{
uint8_t v_res_555_; lean_object* v_r_556_; 
v_res_555_ = lp_FormalLean_List_beq___at___00FormalLean_isYangBaxterPair_spec__0(v_x_553_, v_x_554_);
lean_dec(v_x_554_);
lean_dec(v_x_553_);
v_r_556_ = lean_box(v_res_555_);
return v_r_556_;
}
}
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_isYangBaxterPair(lean_object* v_w1_581_, lean_object* v_w2_582_){
_start:
{
lean_object* v___x_583_; uint8_t v___x_584_; 
v___x_583_ = ((lean_object*)(lp_FormalLean_FormalLean_isYangBaxterPair___closed__2));
v___x_584_ = lp_FormalLean_List_beq___at___00FormalLean_isYangBaxterPair_spec__0(v_w1_581_, v___x_583_);
if (v___x_584_ == 0)
{
return v___x_584_;
}
else
{
lean_object* v___x_585_; uint8_t v___x_586_; 
v___x_585_ = ((lean_object*)(lp_FormalLean_FormalLean_isYangBaxterPair___closed__5));
v___x_586_ = lp_FormalLean_List_beq___at___00FormalLean_isYangBaxterPair_spec__0(v_w2_582_, v___x_585_);
return v___x_586_;
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_isYangBaxterPair___boxed(lean_object* v_w1_587_, lean_object* v_w2_588_){
_start:
{
uint8_t v_res_589_; lean_object* v_r_590_; 
v_res_589_ = lp_FormalLean_FormalLean_isYangBaxterPair(v_w1_587_, v_w2_588_);
lean_dec(v_w2_588_);
lean_dec(v_w1_587_);
v_r_590_ = lean_box(v_res_589_);
return v_r_590_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_fib(lean_object* v_x_591_){
_start:
{
lean_object* v_zero_592_; uint8_t v_isZero_593_; 
v_zero_592_ = lean_unsigned_to_nat(0u);
v_isZero_593_ = lean_nat_dec_eq(v_x_591_, v_zero_592_);
if (v_isZero_593_ == 1)
{
return v_zero_592_;
}
else
{
lean_object* v_one_594_; lean_object* v_n_595_; uint8_t v_isZero_596_; 
v_one_594_ = lean_unsigned_to_nat(1u);
v_n_595_ = lean_nat_sub(v_x_591_, v_one_594_);
v_isZero_596_ = lean_nat_dec_eq(v_n_595_, v_zero_592_);
if (v_isZero_596_ == 1)
{
lean_dec(v_n_595_);
return v_one_594_;
}
else
{
lean_object* v_n_597_; lean_object* v___x_598_; lean_object* v___x_599_; lean_object* v___x_600_; lean_object* v___x_601_; 
v_n_597_ = lean_nat_sub(v_n_595_, v_one_594_);
lean_dec(v_n_595_);
v___x_598_ = lean_nat_add(v_n_597_, v_one_594_);
v___x_599_ = lp_FormalLean_FormalLean_fib(v___x_598_);
lean_dec(v___x_598_);
v___x_600_ = lp_FormalLean_FormalLean_fib(v_n_597_);
lean_dec(v_n_597_);
v___x_601_ = lean_nat_add(v___x_599_, v___x_600_);
lean_dec(v___x_600_);
lean_dec(v___x_599_);
return v___x_601_;
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_fib___boxed(lean_object* v_x_602_){
_start:
{
lean_object* v_res_603_; 
v_res_603_ = lp_FormalLean_FormalLean_fib(v_x_602_);
lean_dec(v_x_602_);
return v_res_603_;
}
}
lean_object* initialize_Init(uint8_t builtin);
lean_object* initialize_Init(uint8_t builtin);
static bool _G_initialized = false;
LEAN_EXPORT lean_object* initialize_FormalLean_FormalLean(uint8_t builtin) {
lean_object * res;
if (_G_initialized) return lean_io_result_mk_ok(lean_box(0));
_G_initialized = true;
res = initialize_Init(builtin);
if (lean_io_result_is_error(res)) return res;
lean_dec_ref(res);
res = initialize_Init(builtin);
if (lean_io_result_is_error(res)) return res;
lean_dec_ref(res);
return lean_io_result_mk_ok(lean_box(0));
}
#ifdef __cplusplus
}
#endif
