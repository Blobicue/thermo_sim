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
lean_object* lean_nat_add(lean_object*, lean_object*);
uint8_t lean_nat_dec_le(lean_object*, lean_object*);
lean_object* l_Nat_reprFast(lean_object*);
lean_object* l_Repr_addAppParen(lean_object*, lean_object*);
uint8_t lean_nat_dec_le(lean_object*, lean_object*);
lean_object* lean_nat_to_int(lean_object*);
lean_object* lean_nat_mod(lean_object*, lean_object*);
lean_object* lean_nat_mul(lean_object*, lean_object*);
lean_object* lean_nat_sub(lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cTrue___redArg(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cTrue___redArg___boxed(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cTrue(lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cTrue___boxed(lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cFalse___redArg(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cFalse___redArg___boxed(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cFalse(lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cFalse___boxed(lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cNot___redArg(lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cNot(lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cAnd___redArg(lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cAnd(lean_object*, lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cOr___redArg(lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cOr(lean_object*, lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cXor___redArg(lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cXor(lean_object*, lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_boolToChurch___redArg(uint8_t, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_boolToChurch___redArg___boxed(lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_boolToChurch(uint8_t, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_boolToChurch___boxed(lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_churchToBool(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_churchToBool___boxed(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cZero___redArg(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cZero___redArg___boxed(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cZero(lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cZero___boxed(lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cSucc___redArg(lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cSucc(lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cAdd___redArg(lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cAdd(lean_object*, lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cMul___redArg(lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cMul(lean_object*, lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_churchToNat___lam__0(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_churchToNat___lam__0___boxed(lean_object*);
static const lean_closure_object lp_FormalLean_FormalLean_churchToNat___closed__0_value = {.m_header = {.m_rc = 0, .m_cs_sz = sizeof(lean_closure_object) + sizeof(void*)*0, .m_other = 0, .m_tag = 245}, .m_fun = (void*)lp_FormalLean_FormalLean_churchToNat___lam__0___boxed, .m_arity = 1, .m_num_fixed = 0, .m_objs = {} };
static const lean_object* lp_FormalLean_FormalLean_churchToNat___closed__0 = (const lean_object*)&lp_FormalLean_FormalLean_churchToNat___closed__0_value;
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_churchToNat(lean_object*);
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_nandGate(uint8_t, uint8_t);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_nandGate___boxed(lean_object*, lean_object*);
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_norGate(uint8_t, uint8_t);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_norGate___boxed(lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_boolToNat(uint8_t);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_boolToNat___boxed(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_halfAdder(uint8_t, uint8_t);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_halfAdder___boxed(lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_fullAdder(uint8_t, uint8_t, uint8_t);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_fullAdder___boxed(lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_bitsToNat(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_bitsToNat___boxed(lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_rippleCarryAdd(lean_object*, lean_object*, uint8_t);
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_rippleCarryAdd___boxed(lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_rippleCarryAdd_match__5_splitter___redArg(lean_object*, lean_object*, lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_rippleCarryAdd_match__5_splitter(lean_object*, lean_object*, lean_object*, lean_object*, lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_rippleCarryAdd_match__3_splitter___redArg(lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_rippleCarryAdd_match__3_splitter(lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_rippleCarryAdd_match__1_splitter___redArg(lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_rippleCarryAdd_match__1_splitter(lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_bitsToNat_match__1_splitter___redArg(lean_object*, lean_object*, lean_object*);
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_bitsToNat_match__1_splitter(lean_object*, lean_object*, lean_object*, lean_object*);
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
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cTrue___redArg(lean_object* v_t_1_){
_start:
{
lean_inc(v_t_1_);
return v_t_1_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cTrue___redArg___boxed(lean_object* v_t_2_){
_start:
{
lean_object* v_res_3_; 
v_res_3_ = lp_FormalLean_FormalLean_cTrue___redArg(v_t_2_);
lean_dec(v_t_2_);
return v_res_3_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cTrue(lean_object* v_00_u03b1_4_, lean_object* v_t_5_, lean_object* v_x_6_){
_start:
{
lean_inc(v_t_5_);
return v_t_5_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cTrue___boxed(lean_object* v_00_u03b1_7_, lean_object* v_t_8_, lean_object* v_x_9_){
_start:
{
lean_object* v_res_10_; 
v_res_10_ = lp_FormalLean_FormalLean_cTrue(v_00_u03b1_7_, v_t_8_, v_x_9_);
lean_dec(v_x_9_);
lean_dec(v_t_8_);
return v_res_10_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cFalse___redArg(lean_object* v_f_11_){
_start:
{
lean_inc(v_f_11_);
return v_f_11_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cFalse___redArg___boxed(lean_object* v_f_12_){
_start:
{
lean_object* v_res_13_; 
v_res_13_ = lp_FormalLean_FormalLean_cFalse___redArg(v_f_12_);
lean_dec(v_f_12_);
return v_res_13_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cFalse(lean_object* v_00_u03b1_14_, lean_object* v_x_15_, lean_object* v_f_16_){
_start:
{
lean_inc(v_f_16_);
return v_f_16_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cFalse___boxed(lean_object* v_00_u03b1_17_, lean_object* v_x_18_, lean_object* v_f_19_){
_start:
{
lean_object* v_res_20_; 
v_res_20_ = lp_FormalLean_FormalLean_cFalse(v_00_u03b1_17_, v_x_18_, v_f_19_);
lean_dec(v_f_19_);
lean_dec(v_x_18_);
return v_res_20_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cNot___redArg(lean_object* v_b_21_, lean_object* v_t_22_, lean_object* v_f_23_){
_start:
{
lean_object* v___x_24_; 
v___x_24_ = lean_apply_3(v_b_21_, lean_box(0), v_f_23_, v_t_22_);
return v___x_24_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cNot(lean_object* v_b_25_, lean_object* v_00_u03b1_26_, lean_object* v_t_27_, lean_object* v_f_28_){
_start:
{
lean_object* v___x_29_; 
v___x_29_ = lean_apply_3(v_b_25_, lean_box(0), v_f_28_, v_t_27_);
return v___x_29_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cAnd___redArg(lean_object* v_a_30_, lean_object* v_b_31_, lean_object* v_t_32_, lean_object* v_f_33_){
_start:
{
lean_object* v___x_34_; lean_object* v___x_35_; 
lean_inc(v_f_33_);
v___x_34_ = lean_apply_3(v_b_31_, lean_box(0), v_t_32_, v_f_33_);
v___x_35_ = lean_apply_3(v_a_30_, lean_box(0), v___x_34_, v_f_33_);
return v___x_35_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cAnd(lean_object* v_a_36_, lean_object* v_b_37_, lean_object* v_00_u03b1_38_, lean_object* v_t_39_, lean_object* v_f_40_){
_start:
{
lean_object* v___x_41_; 
v___x_41_ = lp_FormalLean_FormalLean_cAnd___redArg(v_a_36_, v_b_37_, v_t_39_, v_f_40_);
return v___x_41_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cOr___redArg(lean_object* v_a_42_, lean_object* v_b_43_, lean_object* v_t_44_, lean_object* v_f_45_){
_start:
{
lean_object* v___x_46_; lean_object* v___x_47_; 
lean_inc(v_t_44_);
v___x_46_ = lean_apply_3(v_b_43_, lean_box(0), v_t_44_, v_f_45_);
v___x_47_ = lean_apply_3(v_a_42_, lean_box(0), v_t_44_, v___x_46_);
return v___x_47_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cOr(lean_object* v_a_48_, lean_object* v_b_49_, lean_object* v_00_u03b1_50_, lean_object* v_t_51_, lean_object* v_f_52_){
_start:
{
lean_object* v___x_53_; 
v___x_53_ = lp_FormalLean_FormalLean_cOr___redArg(v_a_48_, v_b_49_, v_t_51_, v_f_52_);
return v___x_53_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cXor___redArg(lean_object* v_a_54_, lean_object* v_b_55_, lean_object* v_t_56_, lean_object* v_f_57_){
_start:
{
lean_object* v___x_58_; lean_object* v___x_59_; lean_object* v___x_60_; 
lean_inc(v_b_55_);
lean_inc(v_t_56_);
lean_inc(v_f_57_);
v___x_58_ = lean_apply_3(v_b_55_, lean_box(0), v_f_57_, v_t_56_);
v___x_59_ = lean_apply_3(v_b_55_, lean_box(0), v_t_56_, v_f_57_);
v___x_60_ = lean_apply_3(v_a_54_, lean_box(0), v___x_58_, v___x_59_);
return v___x_60_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cXor(lean_object* v_a_61_, lean_object* v_b_62_, lean_object* v_00_u03b1_63_, lean_object* v_t_64_, lean_object* v_f_65_){
_start:
{
lean_object* v___x_66_; 
v___x_66_ = lp_FormalLean_FormalLean_cXor___redArg(v_a_61_, v_b_62_, v_t_64_, v_f_65_);
return v___x_66_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_boolToChurch___redArg(uint8_t v_b_67_, lean_object* v_a_68_, lean_object* v_a_69_){
_start:
{
if (v_b_67_ == 0)
{
lean_inc(v_a_69_);
return v_a_69_;
}
else
{
lean_inc(v_a_68_);
return v_a_68_;
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_boolToChurch___redArg___boxed(lean_object* v_b_70_, lean_object* v_a_71_, lean_object* v_a_72_){
_start:
{
uint8_t v_b_boxed_73_; lean_object* v_res_74_; 
v_b_boxed_73_ = lean_unbox(v_b_70_);
v_res_74_ = lp_FormalLean_FormalLean_boolToChurch___redArg(v_b_boxed_73_, v_a_71_, v_a_72_);
lean_dec(v_a_72_);
lean_dec(v_a_71_);
return v_res_74_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_boolToChurch(uint8_t v_b_75_, lean_object* v_00_u03b1_76_, lean_object* v_a_77_, lean_object* v_a_78_){
_start:
{
if (v_b_75_ == 0)
{
lean_inc(v_a_78_);
return v_a_78_;
}
else
{
lean_inc(v_a_77_);
return v_a_77_;
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_boolToChurch___boxed(lean_object* v_b_79_, lean_object* v_00_u03b1_80_, lean_object* v_a_81_, lean_object* v_a_82_){
_start:
{
uint8_t v_b_boxed_83_; lean_object* v_res_84_; 
v_b_boxed_83_ = lean_unbox(v_b_79_);
v_res_84_ = lp_FormalLean_FormalLean_boolToChurch(v_b_boxed_83_, v_00_u03b1_80_, v_a_81_, v_a_82_);
lean_dec(v_a_82_);
lean_dec(v_a_81_);
return v_res_84_;
}
}
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_churchToBool(lean_object* v_cb_85_){
_start:
{
uint8_t v___x_86_; uint8_t v___x_87_; lean_object* v___x_88_; lean_object* v___x_89_; lean_object* v___x_90_; uint8_t v___x_91_; 
v___x_86_ = 1;
v___x_87_ = 0;
v___x_88_ = lean_box(v___x_86_);
v___x_89_ = lean_box(v___x_87_);
v___x_90_ = lean_apply_3(v_cb_85_, lean_box(0), v___x_88_, v___x_89_);
v___x_91_ = lean_unbox(v___x_90_);
return v___x_91_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_churchToBool___boxed(lean_object* v_cb_92_){
_start:
{
uint8_t v_res_93_; lean_object* v_r_94_; 
v_res_93_ = lp_FormalLean_FormalLean_churchToBool(v_cb_92_);
v_r_94_ = lean_box(v_res_93_);
return v_r_94_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cZero___redArg(lean_object* v_x_95_){
_start:
{
lean_inc(v_x_95_);
return v_x_95_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cZero___redArg___boxed(lean_object* v_x_96_){
_start:
{
lean_object* v_res_97_; 
v_res_97_ = lp_FormalLean_FormalLean_cZero___redArg(v_x_96_);
lean_dec(v_x_96_);
return v_res_97_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cZero(lean_object* v_00_u03b1_98_, lean_object* v_x_99_, lean_object* v_x_100_){
_start:
{
lean_inc(v_x_100_);
return v_x_100_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cZero___boxed(lean_object* v_00_u03b1_101_, lean_object* v_x_102_, lean_object* v_x_103_){
_start:
{
lean_object* v_res_104_; 
v_res_104_ = lp_FormalLean_FormalLean_cZero(v_00_u03b1_101_, v_x_102_, v_x_103_);
lean_dec(v_x_103_);
lean_dec(v_x_102_);
return v_res_104_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cSucc___redArg(lean_object* v_n_105_, lean_object* v_f_106_, lean_object* v_x_107_){
_start:
{
lean_object* v___x_108_; lean_object* v___x_109_; 
lean_inc(v_f_106_);
v___x_108_ = lean_apply_3(v_n_105_, lean_box(0), v_f_106_, v_x_107_);
v___x_109_ = lean_apply_1(v_f_106_, v___x_108_);
return v___x_109_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cSucc(lean_object* v_n_110_, lean_object* v_00_u03b1_111_, lean_object* v_f_112_, lean_object* v_x_113_){
_start:
{
lean_object* v___x_114_; 
v___x_114_ = lp_FormalLean_FormalLean_cSucc___redArg(v_n_110_, v_f_112_, v_x_113_);
return v___x_114_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cAdd___redArg(lean_object* v_m_115_, lean_object* v_n_116_, lean_object* v_f_117_, lean_object* v_x_118_){
_start:
{
lean_object* v___x_119_; lean_object* v___x_120_; 
lean_inc(v_f_117_);
v___x_119_ = lean_apply_3(v_n_116_, lean_box(0), v_f_117_, v_x_118_);
v___x_120_ = lean_apply_3(v_m_115_, lean_box(0), v_f_117_, v___x_119_);
return v___x_120_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cAdd(lean_object* v_m_121_, lean_object* v_n_122_, lean_object* v_00_u03b1_123_, lean_object* v_f_124_, lean_object* v_x_125_){
_start:
{
lean_object* v___x_126_; 
v___x_126_ = lp_FormalLean_FormalLean_cAdd___redArg(v_m_121_, v_n_122_, v_f_124_, v_x_125_);
return v___x_126_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cMul___redArg(lean_object* v_m_127_, lean_object* v_n_128_, lean_object* v_f_129_, lean_object* v_x_130_){
_start:
{
lean_object* v___x_131_; lean_object* v___x_132_; 
v___x_131_ = lean_apply_2(v_n_128_, lean_box(0), v_f_129_);
v___x_132_ = lean_apply_3(v_m_127_, lean_box(0), v___x_131_, v_x_130_);
return v___x_132_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_cMul(lean_object* v_m_133_, lean_object* v_n_134_, lean_object* v_00_u03b1_135_, lean_object* v_f_136_, lean_object* v_x_137_){
_start:
{
lean_object* v___x_138_; 
v___x_138_ = lp_FormalLean_FormalLean_cMul___redArg(v_m_133_, v_n_134_, v_f_136_, v_x_137_);
return v___x_138_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_churchToNat___lam__0(lean_object* v_n_139_){
_start:
{
lean_object* v___x_140_; lean_object* v___x_141_; 
v___x_140_ = lean_unsigned_to_nat(1u);
v___x_141_ = lean_nat_add(v_n_139_, v___x_140_);
return v___x_141_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_churchToNat___lam__0___boxed(lean_object* v_n_142_){
_start:
{
lean_object* v_res_143_; 
v_res_143_ = lp_FormalLean_FormalLean_churchToNat___lam__0(v_n_142_);
lean_dec(v_n_142_);
return v_res_143_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_churchToNat(lean_object* v_cn_145_){
_start:
{
lean_object* v___f_146_; lean_object* v___x_147_; lean_object* v___x_148_; 
v___f_146_ = ((lean_object*)(lp_FormalLean_FormalLean_churchToNat___closed__0));
v___x_147_ = lean_unsigned_to_nat(0u);
v___x_148_ = lean_apply_3(v_cn_145_, lean_box(0), v___f_146_, v___x_147_);
return v___x_148_;
}
}
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_nandGate(uint8_t v_a_149_, uint8_t v_b_150_){
_start:
{
if (v_a_149_ == 0)
{
uint8_t v___x_151_; 
v___x_151_ = 1;
return v___x_151_;
}
else
{
if (v_b_150_ == 0)
{
return v_a_149_;
}
else
{
uint8_t v___x_152_; 
v___x_152_ = 0;
return v___x_152_;
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_nandGate___boxed(lean_object* v_a_153_, lean_object* v_b_154_){
_start:
{
uint8_t v_a_boxed_155_; uint8_t v_b_boxed_156_; uint8_t v_res_157_; lean_object* v_r_158_; 
v_a_boxed_155_ = lean_unbox(v_a_153_);
v_b_boxed_156_ = lean_unbox(v_b_154_);
v_res_157_ = lp_FormalLean_FormalLean_nandGate(v_a_boxed_155_, v_b_boxed_156_);
v_r_158_ = lean_box(v_res_157_);
return v_r_158_;
}
}
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_norGate(uint8_t v_a_159_, uint8_t v_b_160_){
_start:
{
if (v_a_159_ == 0)
{
if (v_b_160_ == 0)
{
uint8_t v___x_161_; 
v___x_161_ = 1;
return v___x_161_;
}
else
{
return v_a_159_;
}
}
else
{
uint8_t v___x_162_; 
v___x_162_ = 0;
return v___x_162_;
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_norGate___boxed(lean_object* v_a_163_, lean_object* v_b_164_){
_start:
{
uint8_t v_a_boxed_165_; uint8_t v_b_boxed_166_; uint8_t v_res_167_; lean_object* v_r_168_; 
v_a_boxed_165_ = lean_unbox(v_a_163_);
v_b_boxed_166_ = lean_unbox(v_b_164_);
v_res_167_ = lp_FormalLean_FormalLean_norGate(v_a_boxed_165_, v_b_boxed_166_);
v_r_168_ = lean_box(v_res_167_);
return v_r_168_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_boolToNat(uint8_t v_b_169_){
_start:
{
if (v_b_169_ == 0)
{
lean_object* v___x_170_; 
v___x_170_ = lean_unsigned_to_nat(0u);
return v___x_170_;
}
else
{
lean_object* v___x_171_; 
v___x_171_ = lean_unsigned_to_nat(1u);
return v___x_171_;
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_boolToNat___boxed(lean_object* v_b_172_){
_start:
{
uint8_t v_b_boxed_173_; lean_object* v_res_174_; 
v_b_boxed_173_ = lean_unbox(v_b_172_);
v_res_174_ = lp_FormalLean_FormalLean_boolToNat(v_b_boxed_173_);
return v_res_174_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_halfAdder(uint8_t v_a_175_, uint8_t v_b_176_){
_start:
{
uint8_t v___y_178_; 
if (v_a_175_ == 0)
{
if (v_b_176_ == 0)
{
goto v___jp_187_;
}
else
{
goto v___jp_185_;
}
}
else
{
if (v_b_176_ == 0)
{
goto v___jp_185_;
}
else
{
goto v___jp_187_;
}
}
v___jp_177_:
{
if (v_a_175_ == 0)
{
lean_object* v___x_179_; lean_object* v___x_180_; lean_object* v___x_181_; 
v___x_179_ = lean_box(v___y_178_);
v___x_180_ = lean_box(v_a_175_);
v___x_181_ = lean_alloc_ctor(0, 2, 0);
lean_ctor_set(v___x_181_, 0, v___x_179_);
lean_ctor_set(v___x_181_, 1, v___x_180_);
return v___x_181_;
}
else
{
lean_object* v___x_182_; lean_object* v___x_183_; lean_object* v___x_184_; 
v___x_182_ = lean_box(v___y_178_);
v___x_183_ = lean_box(v_b_176_);
v___x_184_ = lean_alloc_ctor(0, 2, 0);
lean_ctor_set(v___x_184_, 0, v___x_182_);
lean_ctor_set(v___x_184_, 1, v___x_183_);
return v___x_184_;
}
}
v___jp_185_:
{
uint8_t v___x_186_; 
v___x_186_ = 1;
v___y_178_ = v___x_186_;
goto v___jp_177_;
}
v___jp_187_:
{
uint8_t v___x_188_; 
v___x_188_ = 0;
v___y_178_ = v___x_188_;
goto v___jp_177_;
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_halfAdder___boxed(lean_object* v_a_189_, lean_object* v_b_190_){
_start:
{
uint8_t v_a_boxed_191_; uint8_t v_b_boxed_192_; lean_object* v_res_193_; 
v_a_boxed_191_ = lean_unbox(v_a_189_);
v_b_boxed_192_ = lean_unbox(v_b_190_);
v_res_193_ = lp_FormalLean_FormalLean_halfAdder(v_a_boxed_191_, v_b_boxed_192_);
return v_res_193_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_fullAdder(uint8_t v_a_194_, uint8_t v_b_195_, uint8_t v_cin_196_){
_start:
{
uint8_t v___y_198_; uint8_t v___y_199_; uint8_t v___y_200_; uint8_t v___y_211_; uint8_t v___y_212_; uint8_t v___y_215_; uint8_t v___y_216_; uint8_t v___y_219_; uint8_t v___y_220_; uint8_t v___y_222_; 
if (v_a_194_ == 0)
{
if (v_b_195_ == 0)
{
goto v___jp_225_;
}
else
{
goto v___jp_223_;
}
}
else
{
if (v_b_195_ == 0)
{
goto v___jp_223_;
}
else
{
goto v___jp_225_;
}
}
v___jp_197_:
{
if (v___y_199_ == 0)
{
if (v_cin_196_ == 0)
{
lean_object* v___x_201_; lean_object* v___x_202_; lean_object* v___x_203_; 
v___x_201_ = lean_box(v___y_200_);
v___x_202_ = lean_box(v_cin_196_);
v___x_203_ = lean_alloc_ctor(0, 2, 0);
lean_ctor_set(v___x_203_, 0, v___x_201_);
lean_ctor_set(v___x_203_, 1, v___x_202_);
return v___x_203_;
}
else
{
lean_object* v___x_204_; lean_object* v___x_205_; lean_object* v___x_206_; 
v___x_204_ = lean_box(v___y_200_);
v___x_205_ = lean_box(v___y_198_);
v___x_206_ = lean_alloc_ctor(0, 2, 0);
lean_ctor_set(v___x_206_, 0, v___x_204_);
lean_ctor_set(v___x_206_, 1, v___x_205_);
return v___x_206_;
}
}
else
{
lean_object* v___x_207_; lean_object* v___x_208_; lean_object* v___x_209_; 
v___x_207_ = lean_box(v___y_200_);
v___x_208_ = lean_box(v___y_199_);
v___x_209_ = lean_alloc_ctor(0, 2, 0);
lean_ctor_set(v___x_209_, 0, v___x_207_);
lean_ctor_set(v___x_209_, 1, v___x_208_);
return v___x_209_;
}
}
v___jp_210_:
{
uint8_t v___x_213_; 
v___x_213_ = 1;
v___y_198_ = v___y_212_;
v___y_199_ = v___y_211_;
v___y_200_ = v___x_213_;
goto v___jp_197_;
}
v___jp_214_:
{
uint8_t v___x_217_; 
v___x_217_ = 0;
v___y_198_ = v___y_216_;
v___y_199_ = v___y_215_;
v___y_200_ = v___x_217_;
goto v___jp_197_;
}
v___jp_218_:
{
if (v___y_219_ == 0)
{
if (v_cin_196_ == 0)
{
v___y_215_ = v___y_220_;
v___y_216_ = v___y_219_;
goto v___jp_214_;
}
else
{
v___y_211_ = v___y_220_;
v___y_212_ = v___y_219_;
goto v___jp_210_;
}
}
else
{
if (v_cin_196_ == 0)
{
v___y_211_ = v___y_220_;
v___y_212_ = v___y_219_;
goto v___jp_210_;
}
else
{
v___y_215_ = v___y_220_;
v___y_216_ = v___y_219_;
goto v___jp_214_;
}
}
}
v___jp_221_:
{
if (v_a_194_ == 0)
{
v___y_219_ = v___y_222_;
v___y_220_ = v_a_194_;
goto v___jp_218_;
}
else
{
v___y_219_ = v___y_222_;
v___y_220_ = v_b_195_;
goto v___jp_218_;
}
}
v___jp_223_:
{
uint8_t v___x_224_; 
v___x_224_ = 1;
v___y_222_ = v___x_224_;
goto v___jp_221_;
}
v___jp_225_:
{
uint8_t v___x_226_; 
v___x_226_ = 0;
v___y_222_ = v___x_226_;
goto v___jp_221_;
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_fullAdder___boxed(lean_object* v_a_227_, lean_object* v_b_228_, lean_object* v_cin_229_){
_start:
{
uint8_t v_a_boxed_230_; uint8_t v_b_boxed_231_; uint8_t v_cin_boxed_232_; lean_object* v_res_233_; 
v_a_boxed_230_ = lean_unbox(v_a_227_);
v_b_boxed_231_ = lean_unbox(v_b_228_);
v_cin_boxed_232_ = lean_unbox(v_cin_229_);
v_res_233_ = lp_FormalLean_FormalLean_fullAdder(v_a_boxed_230_, v_b_boxed_231_, v_cin_boxed_232_);
return v_res_233_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_bitsToNat(lean_object* v_x_234_){
_start:
{
if (lean_obj_tag(v_x_234_) == 0)
{
lean_object* v___x_235_; 
v___x_235_ = lean_unsigned_to_nat(0u);
return v___x_235_;
}
else
{
lean_object* v_head_236_; lean_object* v_tail_237_; uint8_t v___x_238_; lean_object* v___x_239_; lean_object* v___x_240_; lean_object* v___x_241_; lean_object* v___x_242_; lean_object* v___x_243_; 
v_head_236_ = lean_ctor_get(v_x_234_, 0);
v_tail_237_ = lean_ctor_get(v_x_234_, 1);
v___x_238_ = lean_unbox(v_head_236_);
v___x_239_ = lp_FormalLean_FormalLean_boolToNat(v___x_238_);
v___x_240_ = lean_unsigned_to_nat(2u);
v___x_241_ = lp_FormalLean_FormalLean_bitsToNat(v_tail_237_);
v___x_242_ = lean_nat_mul(v___x_240_, v___x_241_);
lean_dec(v___x_241_);
v___x_243_ = lean_nat_add(v___x_239_, v___x_242_);
lean_dec(v___x_242_);
lean_dec(v___x_239_);
return v___x_243_;
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_bitsToNat___boxed(lean_object* v_x_244_){
_start:
{
lean_object* v_res_245_; 
v_res_245_ = lp_FormalLean_FormalLean_bitsToNat(v_x_244_);
lean_dec(v_x_244_);
return v_res_245_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_rippleCarryAdd(lean_object* v_as_246_, lean_object* v_bs_247_, uint8_t v_cin_248_){
_start:
{
if (lean_obj_tag(v_as_246_) == 0)
{
if (lean_obj_tag(v_bs_247_) == 0)
{
lean_object* v___x_249_; lean_object* v___x_250_; 
v___x_249_ = lean_box(v_cin_248_);
v___x_250_ = lean_alloc_ctor(0, 2, 0);
lean_ctor_set(v___x_250_, 0, v_bs_247_);
lean_ctor_set(v___x_250_, 1, v___x_249_);
return v___x_250_;
}
else
{
lean_object* v_head_251_; lean_object* v_tail_252_; lean_object* v___x_254_; uint8_t v_isShared_255_; uint8_t v_isSharedCheck_275_; 
v_head_251_ = lean_ctor_get(v_bs_247_, 0);
v_tail_252_ = lean_ctor_get(v_bs_247_, 1);
v_isSharedCheck_275_ = !lean_is_exclusive(v_bs_247_);
if (v_isSharedCheck_275_ == 0)
{
v___x_254_ = v_bs_247_;
v_isShared_255_ = v_isSharedCheck_275_;
goto v_resetjp_253_;
}
else
{
lean_inc(v_tail_252_);
lean_inc(v_head_251_);
lean_dec(v_bs_247_);
v___x_254_ = lean_box(0);
v_isShared_255_ = v_isSharedCheck_275_;
goto v_resetjp_253_;
}
v_resetjp_253_:
{
uint8_t v___x_256_; uint8_t v___x_257_; lean_object* v___x_258_; lean_object* v_fst_259_; lean_object* v_snd_260_; uint8_t v___x_261_; lean_object* v___x_262_; lean_object* v_fst_263_; lean_object* v_snd_264_; lean_object* v___x_266_; uint8_t v_isShared_267_; uint8_t v_isSharedCheck_274_; 
v___x_256_ = 0;
v___x_257_ = lean_unbox(v_head_251_);
lean_dec(v_head_251_);
v___x_258_ = lp_FormalLean_FormalLean_fullAdder(v___x_256_, v___x_257_, v_cin_248_);
v_fst_259_ = lean_ctor_get(v___x_258_, 0);
lean_inc(v_fst_259_);
v_snd_260_ = lean_ctor_get(v___x_258_, 1);
lean_inc(v_snd_260_);
lean_dec_ref(v___x_258_);
v___x_261_ = lean_unbox(v_snd_260_);
lean_dec(v_snd_260_);
v___x_262_ = lp_FormalLean_FormalLean_rippleCarryAdd(v_as_246_, v_tail_252_, v___x_261_);
v_fst_263_ = lean_ctor_get(v___x_262_, 0);
v_snd_264_ = lean_ctor_get(v___x_262_, 1);
v_isSharedCheck_274_ = !lean_is_exclusive(v___x_262_);
if (v_isSharedCheck_274_ == 0)
{
v___x_266_ = v___x_262_;
v_isShared_267_ = v_isSharedCheck_274_;
goto v_resetjp_265_;
}
else
{
lean_inc(v_snd_264_);
lean_inc(v_fst_263_);
lean_dec(v___x_262_);
v___x_266_ = lean_box(0);
v_isShared_267_ = v_isSharedCheck_274_;
goto v_resetjp_265_;
}
v_resetjp_265_:
{
lean_object* v___x_269_; 
if (v_isShared_255_ == 0)
{
lean_ctor_set(v___x_254_, 1, v_fst_263_);
lean_ctor_set(v___x_254_, 0, v_fst_259_);
v___x_269_ = v___x_254_;
goto v_reusejp_268_;
}
else
{
lean_object* v_reuseFailAlloc_273_; 
v_reuseFailAlloc_273_ = lean_alloc_ctor(1, 2, 0);
lean_ctor_set(v_reuseFailAlloc_273_, 0, v_fst_259_);
lean_ctor_set(v_reuseFailAlloc_273_, 1, v_fst_263_);
v___x_269_ = v_reuseFailAlloc_273_;
goto v_reusejp_268_;
}
v_reusejp_268_:
{
lean_object* v___x_271_; 
if (v_isShared_267_ == 0)
{
lean_ctor_set(v___x_266_, 0, v___x_269_);
v___x_271_ = v___x_266_;
goto v_reusejp_270_;
}
else
{
lean_object* v_reuseFailAlloc_272_; 
v_reuseFailAlloc_272_ = lean_alloc_ctor(0, 2, 0);
lean_ctor_set(v_reuseFailAlloc_272_, 0, v___x_269_);
lean_ctor_set(v_reuseFailAlloc_272_, 1, v_snd_264_);
v___x_271_ = v_reuseFailAlloc_272_;
goto v_reusejp_270_;
}
v_reusejp_270_:
{
return v___x_271_;
}
}
}
}
}
}
else
{
if (lean_obj_tag(v_bs_247_) == 0)
{
lean_object* v_head_276_; lean_object* v_tail_277_; lean_object* v___x_279_; uint8_t v_isShared_280_; uint8_t v_isSharedCheck_300_; 
v_head_276_ = lean_ctor_get(v_as_246_, 0);
v_tail_277_ = lean_ctor_get(v_as_246_, 1);
v_isSharedCheck_300_ = !lean_is_exclusive(v_as_246_);
if (v_isSharedCheck_300_ == 0)
{
v___x_279_ = v_as_246_;
v_isShared_280_ = v_isSharedCheck_300_;
goto v_resetjp_278_;
}
else
{
lean_inc(v_tail_277_);
lean_inc(v_head_276_);
lean_dec(v_as_246_);
v___x_279_ = lean_box(0);
v_isShared_280_ = v_isSharedCheck_300_;
goto v_resetjp_278_;
}
v_resetjp_278_:
{
uint8_t v___x_281_; uint8_t v___x_282_; lean_object* v___x_283_; lean_object* v_fst_284_; lean_object* v_snd_285_; uint8_t v___x_286_; lean_object* v___x_287_; lean_object* v_fst_288_; lean_object* v_snd_289_; lean_object* v___x_291_; uint8_t v_isShared_292_; uint8_t v_isSharedCheck_299_; 
v___x_281_ = 0;
v___x_282_ = lean_unbox(v_head_276_);
lean_dec(v_head_276_);
v___x_283_ = lp_FormalLean_FormalLean_fullAdder(v___x_282_, v___x_281_, v_cin_248_);
v_fst_284_ = lean_ctor_get(v___x_283_, 0);
lean_inc(v_fst_284_);
v_snd_285_ = lean_ctor_get(v___x_283_, 1);
lean_inc(v_snd_285_);
lean_dec_ref(v___x_283_);
v___x_286_ = lean_unbox(v_snd_285_);
lean_dec(v_snd_285_);
v___x_287_ = lp_FormalLean_FormalLean_rippleCarryAdd(v_tail_277_, v_bs_247_, v___x_286_);
v_fst_288_ = lean_ctor_get(v___x_287_, 0);
v_snd_289_ = lean_ctor_get(v___x_287_, 1);
v_isSharedCheck_299_ = !lean_is_exclusive(v___x_287_);
if (v_isSharedCheck_299_ == 0)
{
v___x_291_ = v___x_287_;
v_isShared_292_ = v_isSharedCheck_299_;
goto v_resetjp_290_;
}
else
{
lean_inc(v_snd_289_);
lean_inc(v_fst_288_);
lean_dec(v___x_287_);
v___x_291_ = lean_box(0);
v_isShared_292_ = v_isSharedCheck_299_;
goto v_resetjp_290_;
}
v_resetjp_290_:
{
lean_object* v___x_294_; 
if (v_isShared_280_ == 0)
{
lean_ctor_set(v___x_279_, 1, v_fst_288_);
lean_ctor_set(v___x_279_, 0, v_fst_284_);
v___x_294_ = v___x_279_;
goto v_reusejp_293_;
}
else
{
lean_object* v_reuseFailAlloc_298_; 
v_reuseFailAlloc_298_ = lean_alloc_ctor(1, 2, 0);
lean_ctor_set(v_reuseFailAlloc_298_, 0, v_fst_284_);
lean_ctor_set(v_reuseFailAlloc_298_, 1, v_fst_288_);
v___x_294_ = v_reuseFailAlloc_298_;
goto v_reusejp_293_;
}
v_reusejp_293_:
{
lean_object* v___x_296_; 
if (v_isShared_292_ == 0)
{
lean_ctor_set(v___x_291_, 0, v___x_294_);
v___x_296_ = v___x_291_;
goto v_reusejp_295_;
}
else
{
lean_object* v_reuseFailAlloc_297_; 
v_reuseFailAlloc_297_ = lean_alloc_ctor(0, 2, 0);
lean_ctor_set(v_reuseFailAlloc_297_, 0, v___x_294_);
lean_ctor_set(v_reuseFailAlloc_297_, 1, v_snd_289_);
v___x_296_ = v_reuseFailAlloc_297_;
goto v_reusejp_295_;
}
v_reusejp_295_:
{
return v___x_296_;
}
}
}
}
}
else
{
lean_object* v_head_301_; lean_object* v_tail_302_; lean_object* v_head_303_; lean_object* v_tail_304_; lean_object* v___x_306_; uint8_t v_isShared_307_; uint8_t v_isSharedCheck_327_; 
v_head_301_ = lean_ctor_get(v_as_246_, 0);
lean_inc(v_head_301_);
v_tail_302_ = lean_ctor_get(v_as_246_, 1);
lean_inc(v_tail_302_);
lean_dec_ref_known(v_as_246_, 2);
v_head_303_ = lean_ctor_get(v_bs_247_, 0);
v_tail_304_ = lean_ctor_get(v_bs_247_, 1);
v_isSharedCheck_327_ = !lean_is_exclusive(v_bs_247_);
if (v_isSharedCheck_327_ == 0)
{
v___x_306_ = v_bs_247_;
v_isShared_307_ = v_isSharedCheck_327_;
goto v_resetjp_305_;
}
else
{
lean_inc(v_tail_304_);
lean_inc(v_head_303_);
lean_dec(v_bs_247_);
v___x_306_ = lean_box(0);
v_isShared_307_ = v_isSharedCheck_327_;
goto v_resetjp_305_;
}
v_resetjp_305_:
{
uint8_t v___x_308_; uint8_t v___x_309_; lean_object* v___x_310_; lean_object* v_fst_311_; lean_object* v_snd_312_; uint8_t v___x_313_; lean_object* v___x_314_; lean_object* v_fst_315_; lean_object* v_snd_316_; lean_object* v___x_318_; uint8_t v_isShared_319_; uint8_t v_isSharedCheck_326_; 
v___x_308_ = lean_unbox(v_head_301_);
lean_dec(v_head_301_);
v___x_309_ = lean_unbox(v_head_303_);
lean_dec(v_head_303_);
v___x_310_ = lp_FormalLean_FormalLean_fullAdder(v___x_308_, v___x_309_, v_cin_248_);
v_fst_311_ = lean_ctor_get(v___x_310_, 0);
lean_inc(v_fst_311_);
v_snd_312_ = lean_ctor_get(v___x_310_, 1);
lean_inc(v_snd_312_);
lean_dec_ref(v___x_310_);
v___x_313_ = lean_unbox(v_snd_312_);
lean_dec(v_snd_312_);
v___x_314_ = lp_FormalLean_FormalLean_rippleCarryAdd(v_tail_302_, v_tail_304_, v___x_313_);
v_fst_315_ = lean_ctor_get(v___x_314_, 0);
v_snd_316_ = lean_ctor_get(v___x_314_, 1);
v_isSharedCheck_326_ = !lean_is_exclusive(v___x_314_);
if (v_isSharedCheck_326_ == 0)
{
v___x_318_ = v___x_314_;
v_isShared_319_ = v_isSharedCheck_326_;
goto v_resetjp_317_;
}
else
{
lean_inc(v_snd_316_);
lean_inc(v_fst_315_);
lean_dec(v___x_314_);
v___x_318_ = lean_box(0);
v_isShared_319_ = v_isSharedCheck_326_;
goto v_resetjp_317_;
}
v_resetjp_317_:
{
lean_object* v___x_321_; 
if (v_isShared_307_ == 0)
{
lean_ctor_set(v___x_306_, 1, v_fst_315_);
lean_ctor_set(v___x_306_, 0, v_fst_311_);
v___x_321_ = v___x_306_;
goto v_reusejp_320_;
}
else
{
lean_object* v_reuseFailAlloc_325_; 
v_reuseFailAlloc_325_ = lean_alloc_ctor(1, 2, 0);
lean_ctor_set(v_reuseFailAlloc_325_, 0, v_fst_311_);
lean_ctor_set(v_reuseFailAlloc_325_, 1, v_fst_315_);
v___x_321_ = v_reuseFailAlloc_325_;
goto v_reusejp_320_;
}
v_reusejp_320_:
{
lean_object* v___x_323_; 
if (v_isShared_319_ == 0)
{
lean_ctor_set(v___x_318_, 0, v___x_321_);
v___x_323_ = v___x_318_;
goto v_reusejp_322_;
}
else
{
lean_object* v_reuseFailAlloc_324_; 
v_reuseFailAlloc_324_ = lean_alloc_ctor(0, 2, 0);
lean_ctor_set(v_reuseFailAlloc_324_, 0, v___x_321_);
lean_ctor_set(v_reuseFailAlloc_324_, 1, v_snd_316_);
v___x_323_ = v_reuseFailAlloc_324_;
goto v_reusejp_322_;
}
v_reusejp_322_:
{
return v___x_323_;
}
}
}
}
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_rippleCarryAdd___boxed(lean_object* v_as_328_, lean_object* v_bs_329_, lean_object* v_cin_330_){
_start:
{
uint8_t v_cin_boxed_331_; lean_object* v_res_332_; 
v_cin_boxed_331_ = lean_unbox(v_cin_330_);
v_res_332_ = lp_FormalLean_FormalLean_rippleCarryAdd(v_as_328_, v_bs_329_, v_cin_boxed_331_);
return v_res_332_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_rippleCarryAdd_match__5_splitter___redArg(lean_object* v_as_333_, lean_object* v_bs_334_, lean_object* v_h__1_335_, lean_object* v_h__2_336_, lean_object* v_h__3_337_, lean_object* v_h__4_338_){
_start:
{
if (lean_obj_tag(v_as_333_) == 0)
{
lean_dec(v_h__4_338_);
lean_dec(v_h__2_336_);
if (lean_obj_tag(v_bs_334_) == 0)
{
lean_object* v___x_339_; lean_object* v___x_340_; 
lean_dec(v_h__3_337_);
v___x_339_ = lean_box(0);
v___x_340_ = lean_apply_1(v_h__1_335_, v___x_339_);
return v___x_340_;
}
else
{
lean_object* v_head_341_; lean_object* v_tail_342_; lean_object* v___x_343_; 
lean_dec(v_h__1_335_);
v_head_341_ = lean_ctor_get(v_bs_334_, 0);
lean_inc(v_head_341_);
v_tail_342_ = lean_ctor_get(v_bs_334_, 1);
lean_inc(v_tail_342_);
lean_dec_ref_known(v_bs_334_, 2);
v___x_343_ = lean_apply_2(v_h__3_337_, v_head_341_, v_tail_342_);
return v___x_343_;
}
}
else
{
lean_dec(v_h__3_337_);
lean_dec(v_h__1_335_);
if (lean_obj_tag(v_bs_334_) == 0)
{
lean_object* v_head_344_; lean_object* v_tail_345_; lean_object* v___x_346_; 
lean_dec(v_h__4_338_);
v_head_344_ = lean_ctor_get(v_as_333_, 0);
lean_inc(v_head_344_);
v_tail_345_ = lean_ctor_get(v_as_333_, 1);
lean_inc(v_tail_345_);
lean_dec_ref_known(v_as_333_, 2);
v___x_346_ = lean_apply_2(v_h__2_336_, v_head_344_, v_tail_345_);
return v___x_346_;
}
else
{
lean_object* v_head_347_; lean_object* v_tail_348_; lean_object* v_head_349_; lean_object* v_tail_350_; lean_object* v___x_351_; 
lean_dec(v_h__2_336_);
v_head_347_ = lean_ctor_get(v_as_333_, 0);
lean_inc(v_head_347_);
v_tail_348_ = lean_ctor_get(v_as_333_, 1);
lean_inc(v_tail_348_);
lean_dec_ref_known(v_as_333_, 2);
v_head_349_ = lean_ctor_get(v_bs_334_, 0);
lean_inc(v_head_349_);
v_tail_350_ = lean_ctor_get(v_bs_334_, 1);
lean_inc(v_tail_350_);
lean_dec_ref_known(v_bs_334_, 2);
v___x_351_ = lean_apply_4(v_h__4_338_, v_head_347_, v_tail_348_, v_head_349_, v_tail_350_);
return v___x_351_;
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_rippleCarryAdd_match__5_splitter(lean_object* v_motive_352_, lean_object* v_as_353_, lean_object* v_bs_354_, lean_object* v_h__1_355_, lean_object* v_h__2_356_, lean_object* v_h__3_357_, lean_object* v_h__4_358_){
_start:
{
if (lean_obj_tag(v_as_353_) == 0)
{
lean_dec(v_h__4_358_);
lean_dec(v_h__2_356_);
if (lean_obj_tag(v_bs_354_) == 0)
{
lean_object* v___x_359_; lean_object* v___x_360_; 
lean_dec(v_h__3_357_);
v___x_359_ = lean_box(0);
v___x_360_ = lean_apply_1(v_h__1_355_, v___x_359_);
return v___x_360_;
}
else
{
lean_object* v_head_361_; lean_object* v_tail_362_; lean_object* v___x_363_; 
lean_dec(v_h__1_355_);
v_head_361_ = lean_ctor_get(v_bs_354_, 0);
lean_inc(v_head_361_);
v_tail_362_ = lean_ctor_get(v_bs_354_, 1);
lean_inc(v_tail_362_);
lean_dec_ref_known(v_bs_354_, 2);
v___x_363_ = lean_apply_2(v_h__3_357_, v_head_361_, v_tail_362_);
return v___x_363_;
}
}
else
{
lean_dec(v_h__3_357_);
lean_dec(v_h__1_355_);
if (lean_obj_tag(v_bs_354_) == 0)
{
lean_object* v_head_364_; lean_object* v_tail_365_; lean_object* v___x_366_; 
lean_dec(v_h__4_358_);
v_head_364_ = lean_ctor_get(v_as_353_, 0);
lean_inc(v_head_364_);
v_tail_365_ = lean_ctor_get(v_as_353_, 1);
lean_inc(v_tail_365_);
lean_dec_ref_known(v_as_353_, 2);
v___x_366_ = lean_apply_2(v_h__2_356_, v_head_364_, v_tail_365_);
return v___x_366_;
}
else
{
lean_object* v_head_367_; lean_object* v_tail_368_; lean_object* v_head_369_; lean_object* v_tail_370_; lean_object* v___x_371_; 
lean_dec(v_h__2_356_);
v_head_367_ = lean_ctor_get(v_as_353_, 0);
lean_inc(v_head_367_);
v_tail_368_ = lean_ctor_get(v_as_353_, 1);
lean_inc(v_tail_368_);
lean_dec_ref_known(v_as_353_, 2);
v_head_369_ = lean_ctor_get(v_bs_354_, 0);
lean_inc(v_head_369_);
v_tail_370_ = lean_ctor_get(v_bs_354_, 1);
lean_inc(v_tail_370_);
lean_dec_ref_known(v_bs_354_, 2);
v___x_371_ = lean_apply_4(v_h__4_358_, v_head_367_, v_tail_368_, v_head_369_, v_tail_370_);
return v___x_371_;
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_rippleCarryAdd_match__3_splitter___redArg(lean_object* v_x_372_, lean_object* v_h__1_373_){
_start:
{
lean_object* v_fst_374_; lean_object* v_snd_375_; lean_object* v___x_376_; 
v_fst_374_ = lean_ctor_get(v_x_372_, 0);
lean_inc(v_fst_374_);
v_snd_375_ = lean_ctor_get(v_x_372_, 1);
lean_inc(v_snd_375_);
lean_dec_ref(v_x_372_);
v___x_376_ = lean_apply_2(v_h__1_373_, v_fst_374_, v_snd_375_);
return v___x_376_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_rippleCarryAdd_match__3_splitter(lean_object* v_motive_377_, lean_object* v_x_378_, lean_object* v_h__1_379_){
_start:
{
lean_object* v_fst_380_; lean_object* v_snd_381_; lean_object* v___x_382_; 
v_fst_380_ = lean_ctor_get(v_x_378_, 0);
lean_inc(v_fst_380_);
v_snd_381_ = lean_ctor_get(v_x_378_, 1);
lean_inc(v_snd_381_);
lean_dec_ref(v_x_378_);
v___x_382_ = lean_apply_2(v_h__1_379_, v_fst_380_, v_snd_381_);
return v___x_382_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_rippleCarryAdd_match__1_splitter___redArg(lean_object* v_x_383_, lean_object* v_h__1_384_){
_start:
{
lean_object* v_fst_385_; lean_object* v_snd_386_; lean_object* v___x_387_; 
v_fst_385_ = lean_ctor_get(v_x_383_, 0);
lean_inc(v_fst_385_);
v_snd_386_ = lean_ctor_get(v_x_383_, 1);
lean_inc(v_snd_386_);
lean_dec_ref(v_x_383_);
v___x_387_ = lean_apply_2(v_h__1_384_, v_fst_385_, v_snd_386_);
return v___x_387_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_rippleCarryAdd_match__1_splitter(lean_object* v_motive_388_, lean_object* v_x_389_, lean_object* v_h__1_390_){
_start:
{
lean_object* v_fst_391_; lean_object* v_snd_392_; lean_object* v___x_393_; 
v_fst_391_ = lean_ctor_get(v_x_389_, 0);
lean_inc(v_fst_391_);
v_snd_392_ = lean_ctor_get(v_x_389_, 1);
lean_inc(v_snd_392_);
lean_dec_ref(v_x_389_);
v___x_393_ = lean_apply_2(v_h__1_390_, v_fst_391_, v_snd_392_);
return v___x_393_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_bitsToNat_match__1_splitter___redArg(lean_object* v_x_394_, lean_object* v_h__1_395_, lean_object* v_h__2_396_){
_start:
{
if (lean_obj_tag(v_x_394_) == 0)
{
lean_object* v___x_397_; lean_object* v___x_398_; 
lean_dec(v_h__2_396_);
v___x_397_ = lean_box(0);
v___x_398_ = lean_apply_1(v_h__1_395_, v___x_397_);
return v___x_398_;
}
else
{
lean_object* v_head_399_; lean_object* v_tail_400_; lean_object* v___x_401_; 
lean_dec(v_h__1_395_);
v_head_399_ = lean_ctor_get(v_x_394_, 0);
lean_inc(v_head_399_);
v_tail_400_ = lean_ctor_get(v_x_394_, 1);
lean_inc(v_tail_400_);
lean_dec_ref_known(v_x_394_, 2);
v___x_401_ = lean_apply_2(v_h__2_396_, v_head_399_, v_tail_400_);
return v___x_401_;
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_bitsToNat_match__1_splitter(lean_object* v_motive_402_, lean_object* v_x_403_, lean_object* v_h__1_404_, lean_object* v_h__2_405_){
_start:
{
if (lean_obj_tag(v_x_403_) == 0)
{
lean_object* v___x_406_; lean_object* v___x_407_; 
lean_dec(v_h__2_405_);
v___x_406_ = lean_box(0);
v___x_407_ = lean_apply_1(v_h__1_404_, v___x_406_);
return v___x_407_;
}
else
{
lean_object* v_head_408_; lean_object* v_tail_409_; lean_object* v___x_410_; 
lean_dec(v_h__1_404_);
v_head_408_ = lean_ctor_get(v_x_403_, 0);
lean_inc(v_head_408_);
v_tail_409_ = lean_ctor_get(v_x_403_, 1);
lean_inc(v_tail_409_);
lean_dec_ref_known(v_x_403_, 2);
v___x_410_ = lean_apply_2(v_h__2_405_, v_head_408_, v_tail_409_);
return v___x_410_;
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_foldPhases(lean_object* v_x_411_){
_start:
{
if (lean_obj_tag(v_x_411_) == 0)
{
lean_object* v___x_412_; 
v___x_412_ = lean_unsigned_to_nat(0u);
return v___x_412_;
}
else
{
lean_object* v_head_413_; lean_object* v_tail_414_; lean_object* v___x_415_; lean_object* v___x_416_; lean_object* v___x_417_; lean_object* v___x_418_; 
v_head_413_ = lean_ctor_get(v_x_411_, 0);
v_tail_414_ = lean_ctor_get(v_x_411_, 1);
v___x_415_ = lp_FormalLean_FormalLean_foldPhases(v_tail_414_);
v___x_416_ = lean_nat_add(v_head_413_, v___x_415_);
lean_dec(v___x_415_);
v___x_417_ = lean_unsigned_to_nat(8u);
v___x_418_ = lean_nat_mod(v___x_416_, v___x_417_);
lean_dec(v___x_416_);
return v___x_418_;
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_foldPhases___boxed(lean_object* v_x_419_){
_start:
{
lean_object* v_res_420_; 
v_res_420_ = lp_FormalLean_FormalLean_foldPhases(v_x_419_);
lean_dec(v_x_419_);
return v_res_420_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_foldPhases_match__1_splitter___redArg(lean_object* v_x_421_, lean_object* v_h__1_422_, lean_object* v_h__2_423_){
_start:
{
if (lean_obj_tag(v_x_421_) == 0)
{
lean_object* v___x_424_; lean_object* v___x_425_; 
lean_dec(v_h__2_423_);
v___x_424_ = lean_box(0);
v___x_425_ = lean_apply_1(v_h__1_422_, v___x_424_);
return v___x_425_;
}
else
{
lean_object* v_head_426_; lean_object* v_tail_427_; lean_object* v___x_428_; 
lean_dec(v_h__1_422_);
v_head_426_ = lean_ctor_get(v_x_421_, 0);
lean_inc(v_head_426_);
v_tail_427_ = lean_ctor_get(v_x_421_, 1);
lean_inc(v_tail_427_);
lean_dec_ref_known(v_x_421_, 2);
v___x_428_ = lean_apply_2(v_h__2_423_, v_head_426_, v_tail_427_);
return v___x_428_;
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_foldPhases_match__1_splitter(lean_object* v_motive_429_, lean_object* v_x_430_, lean_object* v_h__1_431_, lean_object* v_h__2_432_){
_start:
{
if (lean_obj_tag(v_x_430_) == 0)
{
lean_object* v___x_433_; lean_object* v___x_434_; 
lean_dec(v_h__2_432_);
v___x_433_ = lean_box(0);
v___x_434_ = lean_apply_1(v_h__1_431_, v___x_433_);
return v___x_434_;
}
else
{
lean_object* v_head_435_; lean_object* v_tail_436_; lean_object* v___x_437_; 
lean_dec(v_h__1_431_);
v_head_435_ = lean_ctor_get(v_x_430_, 0);
lean_inc(v_head_435_);
v_tail_436_ = lean_ctor_get(v_x_430_, 1);
lean_inc(v_tail_436_);
lean_dec_ref_known(v_x_430_, 2);
v___x_437_ = lean_apply_2(v_h__2_432_, v_head_435_, v_tail_436_);
return v___x_437_;
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_ctorIdx(lean_object* v_x_438_){
_start:
{
switch(lean_obj_tag(v_x_438_))
{
case 0:
{
lean_object* v___x_439_; 
v___x_439_ = lean_unsigned_to_nat(0u);
return v___x_439_;
}
case 1:
{
lean_object* v___x_440_; 
v___x_440_ = lean_unsigned_to_nat(1u);
return v___x_440_;
}
case 2:
{
lean_object* v___x_441_; 
v___x_441_ = lean_unsigned_to_nat(2u);
return v___x_441_;
}
case 3:
{
lean_object* v___x_442_; 
v___x_442_ = lean_unsigned_to_nat(3u);
return v___x_442_;
}
default: 
{
lean_object* v___x_443_; 
v___x_443_ = lean_unsigned_to_nat(4u);
return v___x_443_;
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_ctorIdx___boxed(lean_object* v_x_444_){
_start:
{
lean_object* v_res_445_; 
v_res_445_ = lp_FormalLean_FormalLean_PropAst_ctorIdx(v_x_444_);
lean_dec_ref(v_x_444_);
return v_res_445_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(lean_object* v_t_446_, lean_object* v_k_447_){
_start:
{
switch(lean_obj_tag(v_t_446_))
{
case 0:
{
lean_object* v_name_448_; lean_object* v___x_449_; 
v_name_448_ = lean_ctor_get(v_t_446_, 0);
lean_inc(v_name_448_);
lean_dec_ref_known(v_t_446_, 1);
v___x_449_ = lean_apply_1(v_k_447_, v_name_448_);
return v___x_449_;
}
case 1:
{
lean_object* v_p_450_; lean_object* v___x_451_; 
v_p_450_ = lean_ctor_get(v_t_446_, 0);
lean_inc_ref(v_p_450_);
lean_dec_ref_known(v_t_446_, 1);
v___x_451_ = lean_apply_1(v_k_447_, v_p_450_);
return v___x_451_;
}
default: 
{
lean_object* v_p_452_; lean_object* v_q_453_; lean_object* v___x_454_; 
v_p_452_ = lean_ctor_get(v_t_446_, 0);
lean_inc_ref(v_p_452_);
v_q_453_ = lean_ctor_get(v_t_446_, 1);
lean_inc_ref(v_q_453_);
lean_dec_ref(v_t_446_);
v___x_454_ = lean_apply_2(v_k_447_, v_p_452_, v_q_453_);
return v___x_454_;
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_ctorElim(lean_object* v_motive_455_, lean_object* v_ctorIdx_456_, lean_object* v_t_457_, lean_object* v_h_458_, lean_object* v_k_459_){
_start:
{
lean_object* v___x_460_; 
v___x_460_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_457_, v_k_459_);
return v___x_460_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_ctorElim___boxed(lean_object* v_motive_461_, lean_object* v_ctorIdx_462_, lean_object* v_t_463_, lean_object* v_h_464_, lean_object* v_k_465_){
_start:
{
lean_object* v_res_466_; 
v_res_466_ = lp_FormalLean_FormalLean_PropAst_ctorElim(v_motive_461_, v_ctorIdx_462_, v_t_463_, v_h_464_, v_k_465_);
lean_dec(v_ctorIdx_462_);
return v_res_466_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Var_elim___redArg(lean_object* v_t_467_, lean_object* v_Var_468_){
_start:
{
lean_object* v___x_469_; 
v___x_469_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_467_, v_Var_468_);
return v___x_469_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Var_elim(lean_object* v_motive_470_, lean_object* v_t_471_, lean_object* v_h_472_, lean_object* v_Var_473_){
_start:
{
lean_object* v___x_474_; 
v___x_474_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_471_, v_Var_473_);
return v___x_474_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Not_elim___redArg(lean_object* v_t_475_, lean_object* v_Not_476_){
_start:
{
lean_object* v___x_477_; 
v___x_477_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_475_, v_Not_476_);
return v___x_477_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Not_elim(lean_object* v_motive_478_, lean_object* v_t_479_, lean_object* v_h_480_, lean_object* v_Not_481_){
_start:
{
lean_object* v___x_482_; 
v___x_482_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_479_, v_Not_481_);
return v___x_482_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_And_elim___redArg(lean_object* v_t_483_, lean_object* v_And_484_){
_start:
{
lean_object* v___x_485_; 
v___x_485_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_483_, v_And_484_);
return v___x_485_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_And_elim(lean_object* v_motive_486_, lean_object* v_t_487_, lean_object* v_h_488_, lean_object* v_And_489_){
_start:
{
lean_object* v___x_490_; 
v___x_490_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_487_, v_And_489_);
return v___x_490_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Or_elim___redArg(lean_object* v_t_491_, lean_object* v_Or_492_){
_start:
{
lean_object* v___x_493_; 
v___x_493_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_491_, v_Or_492_);
return v___x_493_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Or_elim(lean_object* v_motive_494_, lean_object* v_t_495_, lean_object* v_h_496_, lean_object* v_Or_497_){
_start:
{
lean_object* v___x_498_; 
v___x_498_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_495_, v_Or_497_);
return v___x_498_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Xor_elim___redArg(lean_object* v_t_499_, lean_object* v_Xor_500_){
_start:
{
lean_object* v___x_501_; 
v___x_501_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_499_, v_Xor_500_);
return v___x_501_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Xor_elim(lean_object* v_motive_502_, lean_object* v_t_503_, lean_object* v_h_504_, lean_object* v_Xor_505_){
_start:
{
lean_object* v___x_506_; 
v___x_506_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_503_, v_Xor_505_);
return v___x_506_;
}
}
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_instDecidableEqPropAst_decEq(lean_object* v_x_507_, lean_object* v_x_508_){
_start:
{
switch(lean_obj_tag(v_x_507_))
{
case 0:
{
if (lean_obj_tag(v_x_508_) == 0)
{
lean_object* v_name_509_; lean_object* v_name_510_; uint8_t v___x_511_; 
v_name_509_ = lean_ctor_get(v_x_507_, 0);
v_name_510_ = lean_ctor_get(v_x_508_, 0);
v___x_511_ = lean_nat_dec_eq(v_name_509_, v_name_510_);
return v___x_511_;
}
else
{
uint8_t v___x_512_; 
v___x_512_ = 0;
return v___x_512_;
}
}
case 1:
{
if (lean_obj_tag(v_x_508_) == 1)
{
lean_object* v_p_513_; lean_object* v_p_514_; 
v_p_513_ = lean_ctor_get(v_x_507_, 0);
v_p_514_ = lean_ctor_get(v_x_508_, 0);
v_x_507_ = v_p_513_;
v_x_508_ = v_p_514_;
goto _start;
}
else
{
uint8_t v___x_516_; 
v___x_516_ = 0;
return v___x_516_;
}
}
case 2:
{
if (lean_obj_tag(v_x_508_) == 2)
{
lean_object* v_p_517_; lean_object* v_q_518_; lean_object* v_p_519_; lean_object* v_q_520_; uint8_t v_inst_521_; 
v_p_517_ = lean_ctor_get(v_x_507_, 0);
v_q_518_ = lean_ctor_get(v_x_507_, 1);
v_p_519_ = lean_ctor_get(v_x_508_, 0);
v_q_520_ = lean_ctor_get(v_x_508_, 1);
v_inst_521_ = lp_FormalLean_FormalLean_instDecidableEqPropAst_decEq(v_p_517_, v_p_519_);
if (v_inst_521_ == 0)
{
return v_inst_521_;
}
else
{
v_x_507_ = v_q_518_;
v_x_508_ = v_q_520_;
goto _start;
}
}
else
{
uint8_t v___x_523_; 
v___x_523_ = 0;
return v___x_523_;
}
}
case 3:
{
if (lean_obj_tag(v_x_508_) == 3)
{
lean_object* v_p_524_; lean_object* v_q_525_; lean_object* v_p_526_; lean_object* v_q_527_; uint8_t v_inst_528_; 
v_p_524_ = lean_ctor_get(v_x_507_, 0);
v_q_525_ = lean_ctor_get(v_x_507_, 1);
v_p_526_ = lean_ctor_get(v_x_508_, 0);
v_q_527_ = lean_ctor_get(v_x_508_, 1);
v_inst_528_ = lp_FormalLean_FormalLean_instDecidableEqPropAst_decEq(v_p_524_, v_p_526_);
if (v_inst_528_ == 0)
{
return v_inst_528_;
}
else
{
v_x_507_ = v_q_525_;
v_x_508_ = v_q_527_;
goto _start;
}
}
else
{
uint8_t v___x_530_; 
v___x_530_ = 0;
return v___x_530_;
}
}
default: 
{
if (lean_obj_tag(v_x_508_) == 4)
{
lean_object* v_p_531_; lean_object* v_q_532_; lean_object* v_p_533_; lean_object* v_q_534_; uint8_t v_inst_535_; 
v_p_531_ = lean_ctor_get(v_x_507_, 0);
v_q_532_ = lean_ctor_get(v_x_507_, 1);
v_p_533_ = lean_ctor_get(v_x_508_, 0);
v_q_534_ = lean_ctor_get(v_x_508_, 1);
v_inst_535_ = lp_FormalLean_FormalLean_instDecidableEqPropAst_decEq(v_p_531_, v_p_533_);
if (v_inst_535_ == 0)
{
return v_inst_535_;
}
else
{
v_x_507_ = v_q_532_;
v_x_508_ = v_q_534_;
goto _start;
}
}
else
{
uint8_t v___x_537_; 
v___x_537_ = 0;
return v___x_537_;
}
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instDecidableEqPropAst_decEq___boxed(lean_object* v_x_538_, lean_object* v_x_539_){
_start:
{
uint8_t v_res_540_; lean_object* v_r_541_; 
v_res_540_ = lp_FormalLean_FormalLean_instDecidableEqPropAst_decEq(v_x_538_, v_x_539_);
lean_dec_ref(v_x_539_);
lean_dec_ref(v_x_538_);
v_r_541_ = lean_box(v_res_540_);
return v_r_541_;
}
}
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_instDecidableEqPropAst(lean_object* v_x_542_, lean_object* v_x_543_){
_start:
{
uint8_t v___x_544_; 
v___x_544_ = lp_FormalLean_FormalLean_instDecidableEqPropAst_decEq(v_x_542_, v_x_543_);
return v___x_544_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instDecidableEqPropAst___boxed(lean_object* v_x_545_, lean_object* v_x_546_){
_start:
{
uint8_t v_res_547_; lean_object* v_r_548_; 
v_res_547_ = lp_FormalLean_FormalLean_instDecidableEqPropAst(v_x_545_, v_x_546_);
lean_dec_ref(v_x_546_);
lean_dec_ref(v_x_545_);
v_r_548_ = lean_box(v_res_547_);
return v_r_548_;
}
}
static lean_object* _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3(void){
_start:
{
lean_object* v___x_555_; lean_object* v___x_556_; 
v___x_555_ = lean_unsigned_to_nat(2u);
v___x_556_ = lean_nat_to_int(v___x_555_);
return v___x_556_;
}
}
static lean_object* _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4(void){
_start:
{
lean_object* v___x_557_; lean_object* v___x_558_; 
v___x_557_ = lean_unsigned_to_nat(1u);
v___x_558_ = lean_nat_to_int(v___x_557_);
return v___x_558_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr(lean_object* v_x_583_, lean_object* v_prec_584_){
_start:
{
switch(lean_obj_tag(v_x_583_))
{
case 0:
{
lean_object* v_name_585_; lean_object* v___x_587_; uint8_t v_isShared_588_; uint8_t v_isSharedCheck_605_; 
v_name_585_ = lean_ctor_get(v_x_583_, 0);
v_isSharedCheck_605_ = !lean_is_exclusive(v_x_583_);
if (v_isSharedCheck_605_ == 0)
{
v___x_587_ = v_x_583_;
v_isShared_588_ = v_isSharedCheck_605_;
goto v_resetjp_586_;
}
else
{
lean_inc(v_name_585_);
lean_dec(v_x_583_);
v___x_587_ = lean_box(0);
v_isShared_588_ = v_isSharedCheck_605_;
goto v_resetjp_586_;
}
v_resetjp_586_:
{
lean_object* v___y_590_; lean_object* v___x_601_; uint8_t v___x_602_; 
v___x_601_ = lean_unsigned_to_nat(1024u);
v___x_602_ = lean_nat_dec_le(v___x_601_, v_prec_584_);
if (v___x_602_ == 0)
{
lean_object* v___x_603_; 
v___x_603_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3);
v___y_590_ = v___x_603_;
goto v___jp_589_;
}
else
{
lean_object* v___x_604_; 
v___x_604_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4);
v___y_590_ = v___x_604_;
goto v___jp_589_;
}
v___jp_589_:
{
lean_object* v___x_591_; lean_object* v___x_592_; lean_object* v___x_594_; 
v___x_591_ = ((lean_object*)(lp_FormalLean_FormalLean_instReprPropAst_repr___closed__2));
v___x_592_ = l_Nat_reprFast(v_name_585_);
if (v_isShared_588_ == 0)
{
lean_ctor_set_tag(v___x_587_, 3);
lean_ctor_set(v___x_587_, 0, v___x_592_);
v___x_594_ = v___x_587_;
goto v_reusejp_593_;
}
else
{
lean_object* v_reuseFailAlloc_600_; 
v_reuseFailAlloc_600_ = lean_alloc_ctor(3, 1, 0);
lean_ctor_set(v_reuseFailAlloc_600_, 0, v___x_592_);
v___x_594_ = v_reuseFailAlloc_600_;
goto v_reusejp_593_;
}
v_reusejp_593_:
{
lean_object* v___x_595_; lean_object* v___x_596_; uint8_t v___x_597_; lean_object* v___x_598_; lean_object* v___x_599_; 
v___x_595_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v___x_595_, 0, v___x_591_);
lean_ctor_set(v___x_595_, 1, v___x_594_);
lean_inc(v___y_590_);
v___x_596_ = lean_alloc_ctor(4, 2, 0);
lean_ctor_set(v___x_596_, 0, v___y_590_);
lean_ctor_set(v___x_596_, 1, v___x_595_);
v___x_597_ = 0;
v___x_598_ = lean_alloc_ctor(6, 1, 1);
lean_ctor_set(v___x_598_, 0, v___x_596_);
lean_ctor_set_uint8(v___x_598_, sizeof(void*)*1, v___x_597_);
v___x_599_ = l_Repr_addAppParen(v___x_598_, v_prec_584_);
return v___x_599_;
}
}
}
}
case 1:
{
lean_object* v_p_606_; lean_object* v___x_607_; lean_object* v___y_609_; uint8_t v___x_617_; 
v_p_606_ = lean_ctor_get(v_x_583_, 0);
lean_inc_ref(v_p_606_);
lean_dec_ref_known(v_x_583_, 1);
v___x_607_ = lean_unsigned_to_nat(1024u);
v___x_617_ = lean_nat_dec_le(v___x_607_, v_prec_584_);
if (v___x_617_ == 0)
{
lean_object* v___x_618_; 
v___x_618_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3);
v___y_609_ = v___x_618_;
goto v___jp_608_;
}
else
{
lean_object* v___x_619_; 
v___x_619_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4);
v___y_609_ = v___x_619_;
goto v___jp_608_;
}
v___jp_608_:
{
lean_object* v___x_610_; lean_object* v___x_611_; lean_object* v___x_612_; lean_object* v___x_613_; uint8_t v___x_614_; lean_object* v___x_615_; lean_object* v___x_616_; 
v___x_610_ = ((lean_object*)(lp_FormalLean_FormalLean_instReprPropAst_repr___closed__7));
v___x_611_ = lp_FormalLean_FormalLean_instReprPropAst_repr(v_p_606_, v___x_607_);
v___x_612_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v___x_612_, 0, v___x_610_);
lean_ctor_set(v___x_612_, 1, v___x_611_);
lean_inc(v___y_609_);
v___x_613_ = lean_alloc_ctor(4, 2, 0);
lean_ctor_set(v___x_613_, 0, v___y_609_);
lean_ctor_set(v___x_613_, 1, v___x_612_);
v___x_614_ = 0;
v___x_615_ = lean_alloc_ctor(6, 1, 1);
lean_ctor_set(v___x_615_, 0, v___x_613_);
lean_ctor_set_uint8(v___x_615_, sizeof(void*)*1, v___x_614_);
v___x_616_ = l_Repr_addAppParen(v___x_615_, v_prec_584_);
return v___x_616_;
}
}
case 2:
{
lean_object* v_p_620_; lean_object* v_q_621_; lean_object* v___x_623_; uint8_t v_isShared_624_; uint8_t v_isSharedCheck_644_; 
v_p_620_ = lean_ctor_get(v_x_583_, 0);
v_q_621_ = lean_ctor_get(v_x_583_, 1);
v_isSharedCheck_644_ = !lean_is_exclusive(v_x_583_);
if (v_isSharedCheck_644_ == 0)
{
v___x_623_ = v_x_583_;
v_isShared_624_ = v_isSharedCheck_644_;
goto v_resetjp_622_;
}
else
{
lean_inc(v_q_621_);
lean_inc(v_p_620_);
lean_dec(v_x_583_);
v___x_623_ = lean_box(0);
v_isShared_624_ = v_isSharedCheck_644_;
goto v_resetjp_622_;
}
v_resetjp_622_:
{
lean_object* v___x_625_; lean_object* v___y_627_; uint8_t v___x_641_; 
v___x_625_ = lean_unsigned_to_nat(1024u);
v___x_641_ = lean_nat_dec_le(v___x_625_, v_prec_584_);
if (v___x_641_ == 0)
{
lean_object* v___x_642_; 
v___x_642_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3);
v___y_627_ = v___x_642_;
goto v___jp_626_;
}
else
{
lean_object* v___x_643_; 
v___x_643_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4);
v___y_627_ = v___x_643_;
goto v___jp_626_;
}
v___jp_626_:
{
lean_object* v___x_628_; lean_object* v___x_629_; lean_object* v___x_630_; lean_object* v___x_632_; 
v___x_628_ = lean_box(1);
v___x_629_ = ((lean_object*)(lp_FormalLean_FormalLean_instReprPropAst_repr___closed__10));
v___x_630_ = lp_FormalLean_FormalLean_instReprPropAst_repr(v_p_620_, v___x_625_);
if (v_isShared_624_ == 0)
{
lean_ctor_set_tag(v___x_623_, 5);
lean_ctor_set(v___x_623_, 1, v___x_630_);
lean_ctor_set(v___x_623_, 0, v___x_629_);
v___x_632_ = v___x_623_;
goto v_reusejp_631_;
}
else
{
lean_object* v_reuseFailAlloc_640_; 
v_reuseFailAlloc_640_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v_reuseFailAlloc_640_, 0, v___x_629_);
lean_ctor_set(v_reuseFailAlloc_640_, 1, v___x_630_);
v___x_632_ = v_reuseFailAlloc_640_;
goto v_reusejp_631_;
}
v_reusejp_631_:
{
lean_object* v___x_633_; lean_object* v___x_634_; lean_object* v___x_635_; lean_object* v___x_636_; uint8_t v___x_637_; lean_object* v___x_638_; lean_object* v___x_639_; 
v___x_633_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v___x_633_, 0, v___x_632_);
lean_ctor_set(v___x_633_, 1, v___x_628_);
v___x_634_ = lp_FormalLean_FormalLean_instReprPropAst_repr(v_q_621_, v___x_625_);
v___x_635_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v___x_635_, 0, v___x_633_);
lean_ctor_set(v___x_635_, 1, v___x_634_);
lean_inc(v___y_627_);
v___x_636_ = lean_alloc_ctor(4, 2, 0);
lean_ctor_set(v___x_636_, 0, v___y_627_);
lean_ctor_set(v___x_636_, 1, v___x_635_);
v___x_637_ = 0;
v___x_638_ = lean_alloc_ctor(6, 1, 1);
lean_ctor_set(v___x_638_, 0, v___x_636_);
lean_ctor_set_uint8(v___x_638_, sizeof(void*)*1, v___x_637_);
v___x_639_ = l_Repr_addAppParen(v___x_638_, v_prec_584_);
return v___x_639_;
}
}
}
}
case 3:
{
lean_object* v_p_645_; lean_object* v_q_646_; lean_object* v___x_648_; uint8_t v_isShared_649_; uint8_t v_isSharedCheck_669_; 
v_p_645_ = lean_ctor_get(v_x_583_, 0);
v_q_646_ = lean_ctor_get(v_x_583_, 1);
v_isSharedCheck_669_ = !lean_is_exclusive(v_x_583_);
if (v_isSharedCheck_669_ == 0)
{
v___x_648_ = v_x_583_;
v_isShared_649_ = v_isSharedCheck_669_;
goto v_resetjp_647_;
}
else
{
lean_inc(v_q_646_);
lean_inc(v_p_645_);
lean_dec(v_x_583_);
v___x_648_ = lean_box(0);
v_isShared_649_ = v_isSharedCheck_669_;
goto v_resetjp_647_;
}
v_resetjp_647_:
{
lean_object* v___x_650_; lean_object* v___y_652_; uint8_t v___x_666_; 
v___x_650_ = lean_unsigned_to_nat(1024u);
v___x_666_ = lean_nat_dec_le(v___x_650_, v_prec_584_);
if (v___x_666_ == 0)
{
lean_object* v___x_667_; 
v___x_667_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3);
v___y_652_ = v___x_667_;
goto v___jp_651_;
}
else
{
lean_object* v___x_668_; 
v___x_668_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4);
v___y_652_ = v___x_668_;
goto v___jp_651_;
}
v___jp_651_:
{
lean_object* v___x_653_; lean_object* v___x_654_; lean_object* v___x_655_; lean_object* v___x_657_; 
v___x_653_ = lean_box(1);
v___x_654_ = ((lean_object*)(lp_FormalLean_FormalLean_instReprPropAst_repr___closed__13));
v___x_655_ = lp_FormalLean_FormalLean_instReprPropAst_repr(v_p_645_, v___x_650_);
if (v_isShared_649_ == 0)
{
lean_ctor_set_tag(v___x_648_, 5);
lean_ctor_set(v___x_648_, 1, v___x_655_);
lean_ctor_set(v___x_648_, 0, v___x_654_);
v___x_657_ = v___x_648_;
goto v_reusejp_656_;
}
else
{
lean_object* v_reuseFailAlloc_665_; 
v_reuseFailAlloc_665_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v_reuseFailAlloc_665_, 0, v___x_654_);
lean_ctor_set(v_reuseFailAlloc_665_, 1, v___x_655_);
v___x_657_ = v_reuseFailAlloc_665_;
goto v_reusejp_656_;
}
v_reusejp_656_:
{
lean_object* v___x_658_; lean_object* v___x_659_; lean_object* v___x_660_; lean_object* v___x_661_; uint8_t v___x_662_; lean_object* v___x_663_; lean_object* v___x_664_; 
v___x_658_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v___x_658_, 0, v___x_657_);
lean_ctor_set(v___x_658_, 1, v___x_653_);
v___x_659_ = lp_FormalLean_FormalLean_instReprPropAst_repr(v_q_646_, v___x_650_);
v___x_660_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v___x_660_, 0, v___x_658_);
lean_ctor_set(v___x_660_, 1, v___x_659_);
lean_inc(v___y_652_);
v___x_661_ = lean_alloc_ctor(4, 2, 0);
lean_ctor_set(v___x_661_, 0, v___y_652_);
lean_ctor_set(v___x_661_, 1, v___x_660_);
v___x_662_ = 0;
v___x_663_ = lean_alloc_ctor(6, 1, 1);
lean_ctor_set(v___x_663_, 0, v___x_661_);
lean_ctor_set_uint8(v___x_663_, sizeof(void*)*1, v___x_662_);
v___x_664_ = l_Repr_addAppParen(v___x_663_, v_prec_584_);
return v___x_664_;
}
}
}
}
default: 
{
lean_object* v_p_670_; lean_object* v_q_671_; lean_object* v___x_673_; uint8_t v_isShared_674_; uint8_t v_isSharedCheck_694_; 
v_p_670_ = lean_ctor_get(v_x_583_, 0);
v_q_671_ = lean_ctor_get(v_x_583_, 1);
v_isSharedCheck_694_ = !lean_is_exclusive(v_x_583_);
if (v_isSharedCheck_694_ == 0)
{
v___x_673_ = v_x_583_;
v_isShared_674_ = v_isSharedCheck_694_;
goto v_resetjp_672_;
}
else
{
lean_inc(v_q_671_);
lean_inc(v_p_670_);
lean_dec(v_x_583_);
v___x_673_ = lean_box(0);
v_isShared_674_ = v_isSharedCheck_694_;
goto v_resetjp_672_;
}
v_resetjp_672_:
{
lean_object* v___x_675_; lean_object* v___y_677_; uint8_t v___x_691_; 
v___x_675_ = lean_unsigned_to_nat(1024u);
v___x_691_ = lean_nat_dec_le(v___x_675_, v_prec_584_);
if (v___x_691_ == 0)
{
lean_object* v___x_692_; 
v___x_692_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3);
v___y_677_ = v___x_692_;
goto v___jp_676_;
}
else
{
lean_object* v___x_693_; 
v___x_693_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4);
v___y_677_ = v___x_693_;
goto v___jp_676_;
}
v___jp_676_:
{
lean_object* v___x_678_; lean_object* v___x_679_; lean_object* v___x_680_; lean_object* v___x_682_; 
v___x_678_ = lean_box(1);
v___x_679_ = ((lean_object*)(lp_FormalLean_FormalLean_instReprPropAst_repr___closed__16));
v___x_680_ = lp_FormalLean_FormalLean_instReprPropAst_repr(v_p_670_, v___x_675_);
if (v_isShared_674_ == 0)
{
lean_ctor_set_tag(v___x_673_, 5);
lean_ctor_set(v___x_673_, 1, v___x_680_);
lean_ctor_set(v___x_673_, 0, v___x_679_);
v___x_682_ = v___x_673_;
goto v_reusejp_681_;
}
else
{
lean_object* v_reuseFailAlloc_690_; 
v_reuseFailAlloc_690_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v_reuseFailAlloc_690_, 0, v___x_679_);
lean_ctor_set(v_reuseFailAlloc_690_, 1, v___x_680_);
v___x_682_ = v_reuseFailAlloc_690_;
goto v_reusejp_681_;
}
v_reusejp_681_:
{
lean_object* v___x_683_; lean_object* v___x_684_; lean_object* v___x_685_; lean_object* v___x_686_; uint8_t v___x_687_; lean_object* v___x_688_; lean_object* v___x_689_; 
v___x_683_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v___x_683_, 0, v___x_682_);
lean_ctor_set(v___x_683_, 1, v___x_678_);
v___x_684_ = lp_FormalLean_FormalLean_instReprPropAst_repr(v_q_671_, v___x_675_);
v___x_685_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v___x_685_, 0, v___x_683_);
lean_ctor_set(v___x_685_, 1, v___x_684_);
lean_inc(v___y_677_);
v___x_686_ = lean_alloc_ctor(4, 2, 0);
lean_ctor_set(v___x_686_, 0, v___y_677_);
lean_ctor_set(v___x_686_, 1, v___x_685_);
v___x_687_ = 0;
v___x_688_ = lean_alloc_ctor(6, 1, 1);
lean_ctor_set(v___x_688_, 0, v___x_686_);
lean_ctor_set_uint8(v___x_688_, sizeof(void*)*1, v___x_687_);
v___x_689_ = l_Repr_addAppParen(v___x_688_, v_prec_584_);
return v___x_689_;
}
}
}
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr___boxed(lean_object* v_x_695_, lean_object* v_prec_696_){
_start:
{
lean_object* v_res_697_; 
v_res_697_ = lp_FormalLean_FormalLean_instReprPropAst_repr(v_x_695_, v_prec_696_);
lean_dec(v_prec_696_);
return v_res_697_;
}
}
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_evalAst(lean_object* v_env_700_, lean_object* v_x_701_){
_start:
{
uint8_t v___y_703_; 
switch(lean_obj_tag(v_x_701_))
{
case 0:
{
lean_object* v_name_706_; lean_object* v___x_707_; uint8_t v___x_708_; 
v_name_706_ = lean_ctor_get(v_x_701_, 0);
lean_inc(v_name_706_);
lean_dec_ref_known(v_x_701_, 1);
v___x_707_ = lean_apply_1(v_env_700_, v_name_706_);
v___x_708_ = lean_unbox(v___x_707_);
return v___x_708_;
}
case 1:
{
lean_object* v_p_709_; uint8_t v___x_710_; 
v_p_709_ = lean_ctor_get(v_x_701_, 0);
lean_inc_ref(v_p_709_);
lean_dec_ref_known(v_x_701_, 1);
v___x_710_ = lp_FormalLean_FormalLean_evalAst(v_env_700_, v_p_709_);
if (v___x_710_ == 0)
{
uint8_t v___x_711_; 
v___x_711_ = 1;
return v___x_711_;
}
else
{
uint8_t v___x_712_; 
v___x_712_ = 0;
return v___x_712_;
}
}
case 2:
{
lean_object* v_p_713_; lean_object* v_q_714_; uint8_t v___x_715_; 
v_p_713_ = lean_ctor_get(v_x_701_, 0);
lean_inc_ref(v_p_713_);
v_q_714_ = lean_ctor_get(v_x_701_, 1);
lean_inc_ref(v_q_714_);
lean_dec_ref_known(v_x_701_, 2);
lean_inc_ref(v_env_700_);
v___x_715_ = lp_FormalLean_FormalLean_evalAst(v_env_700_, v_p_713_);
if (v___x_715_ == 0)
{
lean_dec_ref(v_q_714_);
lean_dec_ref(v_env_700_);
return v___x_715_;
}
else
{
v_x_701_ = v_q_714_;
goto _start;
}
}
case 3:
{
lean_object* v_p_717_; lean_object* v_q_718_; uint8_t v___x_719_; 
v_p_717_ = lean_ctor_get(v_x_701_, 0);
lean_inc_ref(v_p_717_);
v_q_718_ = lean_ctor_get(v_x_701_, 1);
lean_inc_ref(v_q_718_);
lean_dec_ref_known(v_x_701_, 2);
lean_inc_ref(v_env_700_);
v___x_719_ = lp_FormalLean_FormalLean_evalAst(v_env_700_, v_p_717_);
if (v___x_719_ == 0)
{
v_x_701_ = v_q_718_;
goto _start;
}
else
{
lean_dec_ref(v_q_718_);
lean_dec_ref(v_env_700_);
return v___x_719_;
}
}
default: 
{
lean_object* v_p_721_; lean_object* v_q_722_; uint8_t v___x_723_; uint8_t v___x_724_; 
v_p_721_ = lean_ctor_get(v_x_701_, 0);
lean_inc_ref(v_p_721_);
v_q_722_ = lean_ctor_get(v_x_701_, 1);
lean_inc_ref(v_q_722_);
lean_dec_ref_known(v_x_701_, 2);
lean_inc_ref(v_env_700_);
v___x_723_ = lp_FormalLean_FormalLean_evalAst(v_env_700_, v_p_721_);
v___x_724_ = lp_FormalLean_FormalLean_evalAst(v_env_700_, v_q_722_);
if (v___x_723_ == 0)
{
if (v___x_724_ == 0)
{
return v___x_724_;
}
else
{
v___y_703_ = v___x_723_;
goto v___jp_702_;
}
}
else
{
v___y_703_ = v___x_724_;
goto v___jp_702_;
}
}
}
v___jp_702_:
{
if (v___y_703_ == 0)
{
uint8_t v___x_704_; 
v___x_704_ = 1;
return v___x_704_;
}
else
{
uint8_t v___x_705_; 
v___x_705_ = 0;
return v___x_705_;
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_evalAst___boxed(lean_object* v_env_725_, lean_object* v_x_726_){
_start:
{
uint8_t v_res_727_; lean_object* v_r_728_; 
v_res_727_ = lp_FormalLean_FormalLean_evalAst(v_env_725_, v_x_726_);
v_r_728_ = lean_box(v_res_727_);
return v_r_728_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_instReprPropAst_repr_match__1_splitter___redArg(lean_object* v_x_729_, lean_object* v_h__1_730_, lean_object* v_h__2_731_, lean_object* v_h__3_732_, lean_object* v_h__4_733_, lean_object* v_h__5_734_){
_start:
{
switch(lean_obj_tag(v_x_729_))
{
case 0:
{
lean_object* v_name_735_; lean_object* v___x_736_; 
lean_dec(v_h__5_734_);
lean_dec(v_h__4_733_);
lean_dec(v_h__3_732_);
lean_dec(v_h__2_731_);
v_name_735_ = lean_ctor_get(v_x_729_, 0);
lean_inc(v_name_735_);
lean_dec_ref_known(v_x_729_, 1);
v___x_736_ = lean_apply_1(v_h__1_730_, v_name_735_);
return v___x_736_;
}
case 1:
{
lean_object* v_p_737_; lean_object* v___x_738_; 
lean_dec(v_h__5_734_);
lean_dec(v_h__4_733_);
lean_dec(v_h__3_732_);
lean_dec(v_h__1_730_);
v_p_737_ = lean_ctor_get(v_x_729_, 0);
lean_inc_ref(v_p_737_);
lean_dec_ref_known(v_x_729_, 1);
v___x_738_ = lean_apply_1(v_h__2_731_, v_p_737_);
return v___x_738_;
}
case 2:
{
lean_object* v_p_739_; lean_object* v_q_740_; lean_object* v___x_741_; 
lean_dec(v_h__5_734_);
lean_dec(v_h__4_733_);
lean_dec(v_h__2_731_);
lean_dec(v_h__1_730_);
v_p_739_ = lean_ctor_get(v_x_729_, 0);
lean_inc_ref(v_p_739_);
v_q_740_ = lean_ctor_get(v_x_729_, 1);
lean_inc_ref(v_q_740_);
lean_dec_ref_known(v_x_729_, 2);
v___x_741_ = lean_apply_2(v_h__3_732_, v_p_739_, v_q_740_);
return v___x_741_;
}
case 3:
{
lean_object* v_p_742_; lean_object* v_q_743_; lean_object* v___x_744_; 
lean_dec(v_h__5_734_);
lean_dec(v_h__3_732_);
lean_dec(v_h__2_731_);
lean_dec(v_h__1_730_);
v_p_742_ = lean_ctor_get(v_x_729_, 0);
lean_inc_ref(v_p_742_);
v_q_743_ = lean_ctor_get(v_x_729_, 1);
lean_inc_ref(v_q_743_);
lean_dec_ref_known(v_x_729_, 2);
v___x_744_ = lean_apply_2(v_h__4_733_, v_p_742_, v_q_743_);
return v___x_744_;
}
default: 
{
lean_object* v_p_745_; lean_object* v_q_746_; lean_object* v___x_747_; 
lean_dec(v_h__4_733_);
lean_dec(v_h__3_732_);
lean_dec(v_h__2_731_);
lean_dec(v_h__1_730_);
v_p_745_ = lean_ctor_get(v_x_729_, 0);
lean_inc_ref(v_p_745_);
v_q_746_ = lean_ctor_get(v_x_729_, 1);
lean_inc_ref(v_q_746_);
lean_dec_ref_known(v_x_729_, 2);
v___x_747_ = lean_apply_2(v_h__5_734_, v_p_745_, v_q_746_);
return v___x_747_;
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_instReprPropAst_repr_match__1_splitter(lean_object* v_motive_748_, lean_object* v_x_749_, lean_object* v_h__1_750_, lean_object* v_h__2_751_, lean_object* v_h__3_752_, lean_object* v_h__4_753_, lean_object* v_h__5_754_){
_start:
{
switch(lean_obj_tag(v_x_749_))
{
case 0:
{
lean_object* v_name_755_; lean_object* v___x_756_; 
lean_dec(v_h__5_754_);
lean_dec(v_h__4_753_);
lean_dec(v_h__3_752_);
lean_dec(v_h__2_751_);
v_name_755_ = lean_ctor_get(v_x_749_, 0);
lean_inc(v_name_755_);
lean_dec_ref_known(v_x_749_, 1);
v___x_756_ = lean_apply_1(v_h__1_750_, v_name_755_);
return v___x_756_;
}
case 1:
{
lean_object* v_p_757_; lean_object* v___x_758_; 
lean_dec(v_h__5_754_);
lean_dec(v_h__4_753_);
lean_dec(v_h__3_752_);
lean_dec(v_h__1_750_);
v_p_757_ = lean_ctor_get(v_x_749_, 0);
lean_inc_ref(v_p_757_);
lean_dec_ref_known(v_x_749_, 1);
v___x_758_ = lean_apply_1(v_h__2_751_, v_p_757_);
return v___x_758_;
}
case 2:
{
lean_object* v_p_759_; lean_object* v_q_760_; lean_object* v___x_761_; 
lean_dec(v_h__5_754_);
lean_dec(v_h__4_753_);
lean_dec(v_h__2_751_);
lean_dec(v_h__1_750_);
v_p_759_ = lean_ctor_get(v_x_749_, 0);
lean_inc_ref(v_p_759_);
v_q_760_ = lean_ctor_get(v_x_749_, 1);
lean_inc_ref(v_q_760_);
lean_dec_ref_known(v_x_749_, 2);
v___x_761_ = lean_apply_2(v_h__3_752_, v_p_759_, v_q_760_);
return v___x_761_;
}
case 3:
{
lean_object* v_p_762_; lean_object* v_q_763_; lean_object* v___x_764_; 
lean_dec(v_h__5_754_);
lean_dec(v_h__3_752_);
lean_dec(v_h__2_751_);
lean_dec(v_h__1_750_);
v_p_762_ = lean_ctor_get(v_x_749_, 0);
lean_inc_ref(v_p_762_);
v_q_763_ = lean_ctor_get(v_x_749_, 1);
lean_inc_ref(v_q_763_);
lean_dec_ref_known(v_x_749_, 2);
v___x_764_ = lean_apply_2(v_h__4_753_, v_p_762_, v_q_763_);
return v___x_764_;
}
default: 
{
lean_object* v_p_765_; lean_object* v_q_766_; lean_object* v___x_767_; 
lean_dec(v_h__4_753_);
lean_dec(v_h__3_752_);
lean_dec(v_h__2_751_);
lean_dec(v_h__1_750_);
v_p_765_ = lean_ctor_get(v_x_749_, 0);
lean_inc_ref(v_p_765_);
v_q_766_ = lean_ctor_get(v_x_749_, 1);
lean_inc_ref(v_q_766_);
lean_dec_ref_known(v_x_749_, 2);
v___x_767_ = lean_apply_2(v_h__5_754_, v_p_765_, v_q_766_);
return v___x_767_;
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_ctorIdx(uint8_t v_x_768_){
_start:
{
switch(v_x_768_)
{
case 0:
{
lean_object* v___x_769_; 
v___x_769_ = lean_unsigned_to_nat(0u);
return v___x_769_;
}
case 1:
{
lean_object* v___x_770_; 
v___x_770_ = lean_unsigned_to_nat(1u);
return v___x_770_;
}
case 2:
{
lean_object* v___x_771_; 
v___x_771_ = lean_unsigned_to_nat(2u);
return v___x_771_;
}
default: 
{
lean_object* v___x_772_; 
v___x_772_ = lean_unsigned_to_nat(3u);
return v___x_772_;
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_ctorIdx___boxed(lean_object* v_x_773_){
_start:
{
uint8_t v_x_boxed_774_; lean_object* v_res_775_; 
v_x_boxed_774_ = lean_unbox(v_x_773_);
v_res_775_ = lp_FormalLean_FormalLean_BraidGen_ctorIdx(v_x_boxed_774_);
return v_res_775_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_toCtorIdx(uint8_t v_x_776_){
_start:
{
lean_object* v___x_777_; 
v___x_777_ = lp_FormalLean_FormalLean_BraidGen_ctorIdx(v_x_776_);
return v___x_777_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_toCtorIdx___boxed(lean_object* v_x_778_){
_start:
{
uint8_t v_x_4__boxed_779_; lean_object* v_res_780_; 
v_x_4__boxed_779_ = lean_unbox(v_x_778_);
v_res_780_ = lp_FormalLean_FormalLean_BraidGen_toCtorIdx(v_x_4__boxed_779_);
return v_res_780_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_ctorElim___redArg(lean_object* v_k_781_){
_start:
{
lean_inc(v_k_781_);
return v_k_781_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_ctorElim___redArg___boxed(lean_object* v_k_782_){
_start:
{
lean_object* v_res_783_; 
v_res_783_ = lp_FormalLean_FormalLean_BraidGen_ctorElim___redArg(v_k_782_);
lean_dec(v_k_782_);
return v_res_783_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_ctorElim(lean_object* v_motive_784_, lean_object* v_ctorIdx_785_, uint8_t v_t_786_, lean_object* v_h_787_, lean_object* v_k_788_){
_start:
{
lean_inc(v_k_788_);
return v_k_788_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_ctorElim___boxed(lean_object* v_motive_789_, lean_object* v_ctorIdx_790_, lean_object* v_t_791_, lean_object* v_h_792_, lean_object* v_k_793_){
_start:
{
uint8_t v_t_boxed_794_; lean_object* v_res_795_; 
v_t_boxed_794_ = lean_unbox(v_t_791_);
v_res_795_ = lp_FormalLean_FormalLean_BraidGen_ctorElim(v_motive_789_, v_ctorIdx_790_, v_t_boxed_794_, v_h_792_, v_k_793_);
lean_dec(v_k_793_);
lean_dec(v_ctorIdx_790_);
return v_res_795_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma1_elim___redArg(lean_object* v_Sigma1_796_){
_start:
{
lean_inc(v_Sigma1_796_);
return v_Sigma1_796_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma1_elim___redArg___boxed(lean_object* v_Sigma1_797_){
_start:
{
lean_object* v_res_798_; 
v_res_798_ = lp_FormalLean_FormalLean_BraidGen_Sigma1_elim___redArg(v_Sigma1_797_);
lean_dec(v_Sigma1_797_);
return v_res_798_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma1_elim(lean_object* v_motive_799_, uint8_t v_t_800_, lean_object* v_h_801_, lean_object* v_Sigma1_802_){
_start:
{
lean_inc(v_Sigma1_802_);
return v_Sigma1_802_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma1_elim___boxed(lean_object* v_motive_803_, lean_object* v_t_804_, lean_object* v_h_805_, lean_object* v_Sigma1_806_){
_start:
{
uint8_t v_t_boxed_807_; lean_object* v_res_808_; 
v_t_boxed_807_ = lean_unbox(v_t_804_);
v_res_808_ = lp_FormalLean_FormalLean_BraidGen_Sigma1_elim(v_motive_803_, v_t_boxed_807_, v_h_805_, v_Sigma1_806_);
lean_dec(v_Sigma1_806_);
return v_res_808_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma2_elim___redArg(lean_object* v_Sigma2_809_){
_start:
{
lean_inc(v_Sigma2_809_);
return v_Sigma2_809_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma2_elim___redArg___boxed(lean_object* v_Sigma2_810_){
_start:
{
lean_object* v_res_811_; 
v_res_811_ = lp_FormalLean_FormalLean_BraidGen_Sigma2_elim___redArg(v_Sigma2_810_);
lean_dec(v_Sigma2_810_);
return v_res_811_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma2_elim(lean_object* v_motive_812_, uint8_t v_t_813_, lean_object* v_h_814_, lean_object* v_Sigma2_815_){
_start:
{
lean_inc(v_Sigma2_815_);
return v_Sigma2_815_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma2_elim___boxed(lean_object* v_motive_816_, lean_object* v_t_817_, lean_object* v_h_818_, lean_object* v_Sigma2_819_){
_start:
{
uint8_t v_t_boxed_820_; lean_object* v_res_821_; 
v_t_boxed_820_ = lean_unbox(v_t_817_);
v_res_821_ = lp_FormalLean_FormalLean_BraidGen_Sigma2_elim(v_motive_816_, v_t_boxed_820_, v_h_818_, v_Sigma2_819_);
lean_dec(v_Sigma2_819_);
return v_res_821_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma1Inv_elim___redArg(lean_object* v_Sigma1Inv_822_){
_start:
{
lean_inc(v_Sigma1Inv_822_);
return v_Sigma1Inv_822_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma1Inv_elim___redArg___boxed(lean_object* v_Sigma1Inv_823_){
_start:
{
lean_object* v_res_824_; 
v_res_824_ = lp_FormalLean_FormalLean_BraidGen_Sigma1Inv_elim___redArg(v_Sigma1Inv_823_);
lean_dec(v_Sigma1Inv_823_);
return v_res_824_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma1Inv_elim(lean_object* v_motive_825_, uint8_t v_t_826_, lean_object* v_h_827_, lean_object* v_Sigma1Inv_828_){
_start:
{
lean_inc(v_Sigma1Inv_828_);
return v_Sigma1Inv_828_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma1Inv_elim___boxed(lean_object* v_motive_829_, lean_object* v_t_830_, lean_object* v_h_831_, lean_object* v_Sigma1Inv_832_){
_start:
{
uint8_t v_t_boxed_833_; lean_object* v_res_834_; 
v_t_boxed_833_ = lean_unbox(v_t_830_);
v_res_834_ = lp_FormalLean_FormalLean_BraidGen_Sigma1Inv_elim(v_motive_829_, v_t_boxed_833_, v_h_831_, v_Sigma1Inv_832_);
lean_dec(v_Sigma1Inv_832_);
return v_res_834_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma2Inv_elim___redArg(lean_object* v_Sigma2Inv_835_){
_start:
{
lean_inc(v_Sigma2Inv_835_);
return v_Sigma2Inv_835_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma2Inv_elim___redArg___boxed(lean_object* v_Sigma2Inv_836_){
_start:
{
lean_object* v_res_837_; 
v_res_837_ = lp_FormalLean_FormalLean_BraidGen_Sigma2Inv_elim___redArg(v_Sigma2Inv_836_);
lean_dec(v_Sigma2Inv_836_);
return v_res_837_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma2Inv_elim(lean_object* v_motive_838_, uint8_t v_t_839_, lean_object* v_h_840_, lean_object* v_Sigma2Inv_841_){
_start:
{
lean_inc(v_Sigma2Inv_841_);
return v_Sigma2Inv_841_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_Sigma2Inv_elim___boxed(lean_object* v_motive_842_, lean_object* v_t_843_, lean_object* v_h_844_, lean_object* v_Sigma2Inv_845_){
_start:
{
uint8_t v_t_boxed_846_; lean_object* v_res_847_; 
v_t_boxed_846_ = lean_unbox(v_t_843_);
v_res_847_ = lp_FormalLean_FormalLean_BraidGen_Sigma2Inv_elim(v_motive_842_, v_t_boxed_846_, v_h_844_, v_Sigma2Inv_845_);
lean_dec(v_Sigma2Inv_845_);
return v_res_847_;
}
}
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_BraidGen_ofNat(lean_object* v_n_848_){
_start:
{
lean_object* v___x_849_; uint8_t v___x_850_; 
v___x_849_ = lean_unsigned_to_nat(1u);
v___x_850_ = lean_nat_dec_le(v_n_848_, v___x_849_);
if (v___x_850_ == 0)
{
lean_object* v___x_851_; uint8_t v___x_852_; 
v___x_851_ = lean_unsigned_to_nat(2u);
v___x_852_ = lean_nat_dec_le(v_n_848_, v___x_851_);
if (v___x_852_ == 0)
{
uint8_t v___x_853_; 
v___x_853_ = 3;
return v___x_853_;
}
else
{
uint8_t v___x_854_; 
v___x_854_ = 2;
return v___x_854_;
}
}
else
{
lean_object* v___x_855_; uint8_t v___x_856_; 
v___x_855_ = lean_unsigned_to_nat(0u);
v___x_856_ = lean_nat_dec_le(v_n_848_, v___x_855_);
if (v___x_856_ == 0)
{
uint8_t v___x_857_; 
v___x_857_ = 1;
return v___x_857_;
}
else
{
uint8_t v___x_858_; 
v___x_858_ = 0;
return v___x_858_;
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_BraidGen_ofNat___boxed(lean_object* v_n_859_){
_start:
{
uint8_t v_res_860_; lean_object* v_r_861_; 
v_res_860_ = lp_FormalLean_FormalLean_BraidGen_ofNat(v_n_859_);
lean_dec(v_n_859_);
v_r_861_ = lean_box(v_res_860_);
return v_r_861_;
}
}
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_instDecidableEqBraidGen(uint8_t v_x_862_, uint8_t v_y_863_){
_start:
{
lean_object* v___x_864_; lean_object* v___x_865_; uint8_t v___x_866_; 
v___x_864_ = lp_FormalLean_FormalLean_BraidGen_ctorIdx(v_x_862_);
v___x_865_ = lp_FormalLean_FormalLean_BraidGen_ctorIdx(v_y_863_);
v___x_866_ = lean_nat_dec_eq(v___x_864_, v___x_865_);
lean_dec(v___x_865_);
lean_dec(v___x_864_);
return v___x_866_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instDecidableEqBraidGen___boxed(lean_object* v_x_867_, lean_object* v_y_868_){
_start:
{
uint8_t v_x_13__boxed_869_; uint8_t v_y_14__boxed_870_; uint8_t v_res_871_; lean_object* v_r_872_; 
v_x_13__boxed_869_ = lean_unbox(v_x_867_);
v_y_14__boxed_870_ = lean_unbox(v_y_868_);
v_res_871_ = lp_FormalLean_FormalLean_instDecidableEqBraidGen(v_x_13__boxed_869_, v_y_14__boxed_870_);
v_r_872_ = lean_box(v_res_871_);
return v_r_872_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instReprBraidGen_repr(uint8_t v_x_885_, lean_object* v_prec_886_){
_start:
{
lean_object* v___y_888_; lean_object* v___y_895_; lean_object* v___y_902_; lean_object* v___y_909_; 
switch(v_x_885_)
{
case 0:
{
lean_object* v___x_915_; uint8_t v___x_916_; 
v___x_915_ = lean_unsigned_to_nat(1024u);
v___x_916_ = lean_nat_dec_le(v___x_915_, v_prec_886_);
if (v___x_916_ == 0)
{
lean_object* v___x_917_; 
v___x_917_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3);
v___y_888_ = v___x_917_;
goto v___jp_887_;
}
else
{
lean_object* v___x_918_; 
v___x_918_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4);
v___y_888_ = v___x_918_;
goto v___jp_887_;
}
}
case 1:
{
lean_object* v___x_919_; uint8_t v___x_920_; 
v___x_919_ = lean_unsigned_to_nat(1024u);
v___x_920_ = lean_nat_dec_le(v___x_919_, v_prec_886_);
if (v___x_920_ == 0)
{
lean_object* v___x_921_; 
v___x_921_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3);
v___y_895_ = v___x_921_;
goto v___jp_894_;
}
else
{
lean_object* v___x_922_; 
v___x_922_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4);
v___y_895_ = v___x_922_;
goto v___jp_894_;
}
}
case 2:
{
lean_object* v___x_923_; uint8_t v___x_924_; 
v___x_923_ = lean_unsigned_to_nat(1024u);
v___x_924_ = lean_nat_dec_le(v___x_923_, v_prec_886_);
if (v___x_924_ == 0)
{
lean_object* v___x_925_; 
v___x_925_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3);
v___y_902_ = v___x_925_;
goto v___jp_901_;
}
else
{
lean_object* v___x_926_; 
v___x_926_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4);
v___y_902_ = v___x_926_;
goto v___jp_901_;
}
}
default: 
{
lean_object* v___x_927_; uint8_t v___x_928_; 
v___x_927_ = lean_unsigned_to_nat(1024u);
v___x_928_ = lean_nat_dec_le(v___x_927_, v_prec_886_);
if (v___x_928_ == 0)
{
lean_object* v___x_929_; 
v___x_929_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3);
v___y_909_ = v___x_929_;
goto v___jp_908_;
}
else
{
lean_object* v___x_930_; 
v___x_930_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4);
v___y_909_ = v___x_930_;
goto v___jp_908_;
}
}
}
v___jp_887_:
{
lean_object* v___x_889_; lean_object* v___x_890_; uint8_t v___x_891_; lean_object* v___x_892_; lean_object* v___x_893_; 
v___x_889_ = ((lean_object*)(lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__1));
lean_inc(v___y_888_);
v___x_890_ = lean_alloc_ctor(4, 2, 0);
lean_ctor_set(v___x_890_, 0, v___y_888_);
lean_ctor_set(v___x_890_, 1, v___x_889_);
v___x_891_ = 0;
v___x_892_ = lean_alloc_ctor(6, 1, 1);
lean_ctor_set(v___x_892_, 0, v___x_890_);
lean_ctor_set_uint8(v___x_892_, sizeof(void*)*1, v___x_891_);
v___x_893_ = l_Repr_addAppParen(v___x_892_, v_prec_886_);
return v___x_893_;
}
v___jp_894_:
{
lean_object* v___x_896_; lean_object* v___x_897_; uint8_t v___x_898_; lean_object* v___x_899_; lean_object* v___x_900_; 
v___x_896_ = ((lean_object*)(lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__3));
lean_inc(v___y_895_);
v___x_897_ = lean_alloc_ctor(4, 2, 0);
lean_ctor_set(v___x_897_, 0, v___y_895_);
lean_ctor_set(v___x_897_, 1, v___x_896_);
v___x_898_ = 0;
v___x_899_ = lean_alloc_ctor(6, 1, 1);
lean_ctor_set(v___x_899_, 0, v___x_897_);
lean_ctor_set_uint8(v___x_899_, sizeof(void*)*1, v___x_898_);
v___x_900_ = l_Repr_addAppParen(v___x_899_, v_prec_886_);
return v___x_900_;
}
v___jp_901_:
{
lean_object* v___x_903_; lean_object* v___x_904_; uint8_t v___x_905_; lean_object* v___x_906_; lean_object* v___x_907_; 
v___x_903_ = ((lean_object*)(lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__5));
lean_inc(v___y_902_);
v___x_904_ = lean_alloc_ctor(4, 2, 0);
lean_ctor_set(v___x_904_, 0, v___y_902_);
lean_ctor_set(v___x_904_, 1, v___x_903_);
v___x_905_ = 0;
v___x_906_ = lean_alloc_ctor(6, 1, 1);
lean_ctor_set(v___x_906_, 0, v___x_904_);
lean_ctor_set_uint8(v___x_906_, sizeof(void*)*1, v___x_905_);
v___x_907_ = l_Repr_addAppParen(v___x_906_, v_prec_886_);
return v___x_907_;
}
v___jp_908_:
{
lean_object* v___x_910_; lean_object* v___x_911_; uint8_t v___x_912_; lean_object* v___x_913_; lean_object* v___x_914_; 
v___x_910_ = ((lean_object*)(lp_FormalLean_FormalLean_instReprBraidGen_repr___closed__7));
lean_inc(v___y_909_);
v___x_911_ = lean_alloc_ctor(4, 2, 0);
lean_ctor_set(v___x_911_, 0, v___y_909_);
lean_ctor_set(v___x_911_, 1, v___x_910_);
v___x_912_ = 0;
v___x_913_ = lean_alloc_ctor(6, 1, 1);
lean_ctor_set(v___x_913_, 0, v___x_911_);
lean_ctor_set_uint8(v___x_913_, sizeof(void*)*1, v___x_912_);
v___x_914_ = l_Repr_addAppParen(v___x_913_, v_prec_886_);
return v___x_914_;
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instReprBraidGen_repr___boxed(lean_object* v_x_931_, lean_object* v_prec_932_){
_start:
{
uint8_t v_x_229__boxed_933_; lean_object* v_res_934_; 
v_x_229__boxed_933_ = lean_unbox(v_x_931_);
v_res_934_ = lp_FormalLean_FormalLean_instReprBraidGen_repr(v_x_229__boxed_933_, v_prec_932_);
lean_dec(v_prec_932_);
return v_res_934_;
}
}
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_instBEqBraidGen_beq(uint8_t v_x_937_, uint8_t v_y_938_){
_start:
{
lean_object* v___x_939_; lean_object* v___x_940_; uint8_t v___x_941_; 
v___x_939_ = lp_FormalLean_FormalLean_BraidGen_ctorIdx(v_x_937_);
v___x_940_ = lp_FormalLean_FormalLean_BraidGen_ctorIdx(v_y_938_);
v___x_941_ = lean_nat_dec_eq(v___x_939_, v___x_940_);
lean_dec(v___x_940_);
lean_dec(v___x_939_);
return v___x_941_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instBEqBraidGen_beq___boxed(lean_object* v_x_942_, lean_object* v_y_943_){
_start:
{
uint8_t v_x_17__boxed_944_; uint8_t v_y_18__boxed_945_; uint8_t v_res_946_; lean_object* v_r_947_; 
v_x_17__boxed_944_ = lean_unbox(v_x_942_);
v_y_18__boxed_945_ = lean_unbox(v_y_943_);
v_res_946_ = lp_FormalLean_FormalLean_instBEqBraidGen_beq(v_x_17__boxed_944_, v_y_18__boxed_945_);
v_r_947_ = lean_box(v_res_946_);
return v_r_947_;
}
}
LEAN_EXPORT uint8_t lp_FormalLean_List_beq___at___00FormalLean_isYangBaxterPair_spec__0(lean_object* v_x_950_, lean_object* v_x_951_){
_start:
{
if (lean_obj_tag(v_x_950_) == 0)
{
if (lean_obj_tag(v_x_951_) == 0)
{
uint8_t v___x_952_; 
v___x_952_ = 1;
return v___x_952_;
}
else
{
uint8_t v___x_953_; 
v___x_953_ = 0;
return v___x_953_;
}
}
else
{
if (lean_obj_tag(v_x_951_) == 0)
{
uint8_t v___x_954_; 
v___x_954_ = 0;
return v___x_954_;
}
else
{
lean_object* v_head_955_; lean_object* v_tail_956_; lean_object* v_head_957_; lean_object* v_tail_958_; uint8_t v___x_959_; uint8_t v___x_960_; uint8_t v___x_961_; 
v_head_955_ = lean_ctor_get(v_x_950_, 0);
v_tail_956_ = lean_ctor_get(v_x_950_, 1);
v_head_957_ = lean_ctor_get(v_x_951_, 0);
v_tail_958_ = lean_ctor_get(v_x_951_, 1);
v___x_959_ = lean_unbox(v_head_955_);
v___x_960_ = lean_unbox(v_head_957_);
v___x_961_ = lp_FormalLean_FormalLean_instBEqBraidGen_beq(v___x_959_, v___x_960_);
if (v___x_961_ == 0)
{
return v___x_961_;
}
else
{
v_x_950_ = v_tail_956_;
v_x_951_ = v_tail_958_;
goto _start;
}
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_List_beq___at___00FormalLean_isYangBaxterPair_spec__0___boxed(lean_object* v_x_963_, lean_object* v_x_964_){
_start:
{
uint8_t v_res_965_; lean_object* v_r_966_; 
v_res_965_ = lp_FormalLean_List_beq___at___00FormalLean_isYangBaxterPair_spec__0(v_x_963_, v_x_964_);
lean_dec(v_x_964_);
lean_dec(v_x_963_);
v_r_966_ = lean_box(v_res_965_);
return v_r_966_;
}
}
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_isYangBaxterPair(lean_object* v_w1_991_, lean_object* v_w2_992_){
_start:
{
lean_object* v___x_993_; uint8_t v___x_994_; 
v___x_993_ = ((lean_object*)(lp_FormalLean_FormalLean_isYangBaxterPair___closed__2));
v___x_994_ = lp_FormalLean_List_beq___at___00FormalLean_isYangBaxterPair_spec__0(v_w1_991_, v___x_993_);
if (v___x_994_ == 0)
{
return v___x_994_;
}
else
{
lean_object* v___x_995_; uint8_t v___x_996_; 
v___x_995_ = ((lean_object*)(lp_FormalLean_FormalLean_isYangBaxterPair___closed__5));
v___x_996_ = lp_FormalLean_List_beq___at___00FormalLean_isYangBaxterPair_spec__0(v_w2_992_, v___x_995_);
return v___x_996_;
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_isYangBaxterPair___boxed(lean_object* v_w1_997_, lean_object* v_w2_998_){
_start:
{
uint8_t v_res_999_; lean_object* v_r_1000_; 
v_res_999_ = lp_FormalLean_FormalLean_isYangBaxterPair(v_w1_997_, v_w2_998_);
lean_dec(v_w2_998_);
lean_dec(v_w1_997_);
v_r_1000_ = lean_box(v_res_999_);
return v_r_1000_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_fib(lean_object* v_x_1001_){
_start:
{
lean_object* v_zero_1002_; uint8_t v_isZero_1003_; 
v_zero_1002_ = lean_unsigned_to_nat(0u);
v_isZero_1003_ = lean_nat_dec_eq(v_x_1001_, v_zero_1002_);
if (v_isZero_1003_ == 1)
{
return v_zero_1002_;
}
else
{
lean_object* v_one_1004_; lean_object* v_n_1005_; uint8_t v_isZero_1006_; 
v_one_1004_ = lean_unsigned_to_nat(1u);
v_n_1005_ = lean_nat_sub(v_x_1001_, v_one_1004_);
v_isZero_1006_ = lean_nat_dec_eq(v_n_1005_, v_zero_1002_);
if (v_isZero_1006_ == 1)
{
lean_dec(v_n_1005_);
return v_one_1004_;
}
else
{
lean_object* v_n_1007_; lean_object* v___x_1008_; lean_object* v___x_1009_; lean_object* v___x_1010_; lean_object* v___x_1011_; 
v_n_1007_ = lean_nat_sub(v_n_1005_, v_one_1004_);
lean_dec(v_n_1005_);
v___x_1008_ = lean_nat_add(v_n_1007_, v_one_1004_);
v___x_1009_ = lp_FormalLean_FormalLean_fib(v___x_1008_);
lean_dec(v___x_1008_);
v___x_1010_ = lp_FormalLean_FormalLean_fib(v_n_1007_);
lean_dec(v_n_1007_);
v___x_1011_ = lean_nat_add(v___x_1009_, v___x_1010_);
lean_dec(v___x_1010_);
lean_dec(v___x_1009_);
return v___x_1011_;
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_fib___boxed(lean_object* v_x_1012_){
_start:
{
lean_object* v_res_1013_; 
v_res_1013_ = lp_FormalLean_FormalLean_fib(v_x_1012_);
lean_dec(v_x_1012_);
return v_res_1013_;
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
