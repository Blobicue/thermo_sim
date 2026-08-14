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
lean_object* l_Nat_reprFast(lean_object*);
lean_object* l_Repr_addAppParen(lean_object*, lean_object*);
uint8_t lean_nat_dec_le(lean_object*, lean_object*);
lean_object* lean_nat_to_int(lean_object*);
uint8_t lean_nat_dec_eq(lean_object*, lean_object*);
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
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_ctorIdx(lean_object* v_x_1_){
_start:
{
switch(lean_obj_tag(v_x_1_))
{
case 0:
{
lean_object* v___x_2_; 
v___x_2_ = lean_unsigned_to_nat(0u);
return v___x_2_;
}
case 1:
{
lean_object* v___x_3_; 
v___x_3_ = lean_unsigned_to_nat(1u);
return v___x_3_;
}
case 2:
{
lean_object* v___x_4_; 
v___x_4_ = lean_unsigned_to_nat(2u);
return v___x_4_;
}
case 3:
{
lean_object* v___x_5_; 
v___x_5_ = lean_unsigned_to_nat(3u);
return v___x_5_;
}
default: 
{
lean_object* v___x_6_; 
v___x_6_ = lean_unsigned_to_nat(4u);
return v___x_6_;
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_ctorIdx___boxed(lean_object* v_x_7_){
_start:
{
lean_object* v_res_8_; 
v_res_8_ = lp_FormalLean_FormalLean_PropAst_ctorIdx(v_x_7_);
lean_dec_ref(v_x_7_);
return v_res_8_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(lean_object* v_t_9_, lean_object* v_k_10_){
_start:
{
switch(lean_obj_tag(v_t_9_))
{
case 0:
{
lean_object* v_name_11_; lean_object* v___x_12_; 
v_name_11_ = lean_ctor_get(v_t_9_, 0);
lean_inc(v_name_11_);
lean_dec_ref_known(v_t_9_, 1);
v___x_12_ = lean_apply_1(v_k_10_, v_name_11_);
return v___x_12_;
}
case 1:
{
lean_object* v_p_13_; lean_object* v___x_14_; 
v_p_13_ = lean_ctor_get(v_t_9_, 0);
lean_inc_ref(v_p_13_);
lean_dec_ref_known(v_t_9_, 1);
v___x_14_ = lean_apply_1(v_k_10_, v_p_13_);
return v___x_14_;
}
default: 
{
lean_object* v_p_15_; lean_object* v_q_16_; lean_object* v___x_17_; 
v_p_15_ = lean_ctor_get(v_t_9_, 0);
lean_inc_ref(v_p_15_);
v_q_16_ = lean_ctor_get(v_t_9_, 1);
lean_inc_ref(v_q_16_);
lean_dec_ref(v_t_9_);
v___x_17_ = lean_apply_2(v_k_10_, v_p_15_, v_q_16_);
return v___x_17_;
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_ctorElim(lean_object* v_motive_18_, lean_object* v_ctorIdx_19_, lean_object* v_t_20_, lean_object* v_h_21_, lean_object* v_k_22_){
_start:
{
lean_object* v___x_23_; 
v___x_23_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_20_, v_k_22_);
return v___x_23_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_ctorElim___boxed(lean_object* v_motive_24_, lean_object* v_ctorIdx_25_, lean_object* v_t_26_, lean_object* v_h_27_, lean_object* v_k_28_){
_start:
{
lean_object* v_res_29_; 
v_res_29_ = lp_FormalLean_FormalLean_PropAst_ctorElim(v_motive_24_, v_ctorIdx_25_, v_t_26_, v_h_27_, v_k_28_);
lean_dec(v_ctorIdx_25_);
return v_res_29_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Var_elim___redArg(lean_object* v_t_30_, lean_object* v_Var_31_){
_start:
{
lean_object* v___x_32_; 
v___x_32_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_30_, v_Var_31_);
return v___x_32_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Var_elim(lean_object* v_motive_33_, lean_object* v_t_34_, lean_object* v_h_35_, lean_object* v_Var_36_){
_start:
{
lean_object* v___x_37_; 
v___x_37_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_34_, v_Var_36_);
return v___x_37_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Not_elim___redArg(lean_object* v_t_38_, lean_object* v_Not_39_){
_start:
{
lean_object* v___x_40_; 
v___x_40_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_38_, v_Not_39_);
return v___x_40_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Not_elim(lean_object* v_motive_41_, lean_object* v_t_42_, lean_object* v_h_43_, lean_object* v_Not_44_){
_start:
{
lean_object* v___x_45_; 
v___x_45_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_42_, v_Not_44_);
return v___x_45_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_And_elim___redArg(lean_object* v_t_46_, lean_object* v_And_47_){
_start:
{
lean_object* v___x_48_; 
v___x_48_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_46_, v_And_47_);
return v___x_48_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_And_elim(lean_object* v_motive_49_, lean_object* v_t_50_, lean_object* v_h_51_, lean_object* v_And_52_){
_start:
{
lean_object* v___x_53_; 
v___x_53_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_50_, v_And_52_);
return v___x_53_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Or_elim___redArg(lean_object* v_t_54_, lean_object* v_Or_55_){
_start:
{
lean_object* v___x_56_; 
v___x_56_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_54_, v_Or_55_);
return v___x_56_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Or_elim(lean_object* v_motive_57_, lean_object* v_t_58_, lean_object* v_h_59_, lean_object* v_Or_60_){
_start:
{
lean_object* v___x_61_; 
v___x_61_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_58_, v_Or_60_);
return v___x_61_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Xor_elim___redArg(lean_object* v_t_62_, lean_object* v_Xor_63_){
_start:
{
lean_object* v___x_64_; 
v___x_64_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_62_, v_Xor_63_);
return v___x_64_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_PropAst_Xor_elim(lean_object* v_motive_65_, lean_object* v_t_66_, lean_object* v_h_67_, lean_object* v_Xor_68_){
_start:
{
lean_object* v___x_69_; 
v___x_69_ = lp_FormalLean_FormalLean_PropAst_ctorElim___redArg(v_t_66_, v_Xor_68_);
return v___x_69_;
}
}
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_instDecidableEqPropAst_decEq(lean_object* v_x_70_, lean_object* v_x_71_){
_start:
{
switch(lean_obj_tag(v_x_70_))
{
case 0:
{
if (lean_obj_tag(v_x_71_) == 0)
{
lean_object* v_name_72_; lean_object* v_name_73_; uint8_t v___x_74_; 
v_name_72_ = lean_ctor_get(v_x_70_, 0);
v_name_73_ = lean_ctor_get(v_x_71_, 0);
v___x_74_ = lean_nat_dec_eq(v_name_72_, v_name_73_);
return v___x_74_;
}
else
{
uint8_t v___x_75_; 
v___x_75_ = 0;
return v___x_75_;
}
}
case 1:
{
if (lean_obj_tag(v_x_71_) == 1)
{
lean_object* v_p_76_; lean_object* v_p_77_; 
v_p_76_ = lean_ctor_get(v_x_70_, 0);
v_p_77_ = lean_ctor_get(v_x_71_, 0);
v_x_70_ = v_p_76_;
v_x_71_ = v_p_77_;
goto _start;
}
else
{
uint8_t v___x_79_; 
v___x_79_ = 0;
return v___x_79_;
}
}
case 2:
{
if (lean_obj_tag(v_x_71_) == 2)
{
lean_object* v_p_80_; lean_object* v_q_81_; lean_object* v_p_82_; lean_object* v_q_83_; uint8_t v_inst_84_; 
v_p_80_ = lean_ctor_get(v_x_70_, 0);
v_q_81_ = lean_ctor_get(v_x_70_, 1);
v_p_82_ = lean_ctor_get(v_x_71_, 0);
v_q_83_ = lean_ctor_get(v_x_71_, 1);
v_inst_84_ = lp_FormalLean_FormalLean_instDecidableEqPropAst_decEq(v_p_80_, v_p_82_);
if (v_inst_84_ == 0)
{
return v_inst_84_;
}
else
{
v_x_70_ = v_q_81_;
v_x_71_ = v_q_83_;
goto _start;
}
}
else
{
uint8_t v___x_86_; 
v___x_86_ = 0;
return v___x_86_;
}
}
case 3:
{
if (lean_obj_tag(v_x_71_) == 3)
{
lean_object* v_p_87_; lean_object* v_q_88_; lean_object* v_p_89_; lean_object* v_q_90_; uint8_t v_inst_91_; 
v_p_87_ = lean_ctor_get(v_x_70_, 0);
v_q_88_ = lean_ctor_get(v_x_70_, 1);
v_p_89_ = lean_ctor_get(v_x_71_, 0);
v_q_90_ = lean_ctor_get(v_x_71_, 1);
v_inst_91_ = lp_FormalLean_FormalLean_instDecidableEqPropAst_decEq(v_p_87_, v_p_89_);
if (v_inst_91_ == 0)
{
return v_inst_91_;
}
else
{
v_x_70_ = v_q_88_;
v_x_71_ = v_q_90_;
goto _start;
}
}
else
{
uint8_t v___x_93_; 
v___x_93_ = 0;
return v___x_93_;
}
}
default: 
{
if (lean_obj_tag(v_x_71_) == 4)
{
lean_object* v_p_94_; lean_object* v_q_95_; lean_object* v_p_96_; lean_object* v_q_97_; uint8_t v_inst_98_; 
v_p_94_ = lean_ctor_get(v_x_70_, 0);
v_q_95_ = lean_ctor_get(v_x_70_, 1);
v_p_96_ = lean_ctor_get(v_x_71_, 0);
v_q_97_ = lean_ctor_get(v_x_71_, 1);
v_inst_98_ = lp_FormalLean_FormalLean_instDecidableEqPropAst_decEq(v_p_94_, v_p_96_);
if (v_inst_98_ == 0)
{
return v_inst_98_;
}
else
{
v_x_70_ = v_q_95_;
v_x_71_ = v_q_97_;
goto _start;
}
}
else
{
uint8_t v___x_100_; 
v___x_100_ = 0;
return v___x_100_;
}
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instDecidableEqPropAst_decEq___boxed(lean_object* v_x_101_, lean_object* v_x_102_){
_start:
{
uint8_t v_res_103_; lean_object* v_r_104_; 
v_res_103_ = lp_FormalLean_FormalLean_instDecidableEqPropAst_decEq(v_x_101_, v_x_102_);
lean_dec_ref(v_x_102_);
lean_dec_ref(v_x_101_);
v_r_104_ = lean_box(v_res_103_);
return v_r_104_;
}
}
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_instDecidableEqPropAst(lean_object* v_x_105_, lean_object* v_x_106_){
_start:
{
uint8_t v___x_107_; 
v___x_107_ = lp_FormalLean_FormalLean_instDecidableEqPropAst_decEq(v_x_105_, v_x_106_);
return v___x_107_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instDecidableEqPropAst___boxed(lean_object* v_x_108_, lean_object* v_x_109_){
_start:
{
uint8_t v_res_110_; lean_object* v_r_111_; 
v_res_110_ = lp_FormalLean_FormalLean_instDecidableEqPropAst(v_x_108_, v_x_109_);
lean_dec_ref(v_x_109_);
lean_dec_ref(v_x_108_);
v_r_111_ = lean_box(v_res_110_);
return v_r_111_;
}
}
static lean_object* _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3(void){
_start:
{
lean_object* v___x_118_; lean_object* v___x_119_; 
v___x_118_ = lean_unsigned_to_nat(2u);
v___x_119_ = lean_nat_to_int(v___x_118_);
return v___x_119_;
}
}
static lean_object* _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4(void){
_start:
{
lean_object* v___x_120_; lean_object* v___x_121_; 
v___x_120_ = lean_unsigned_to_nat(1u);
v___x_121_ = lean_nat_to_int(v___x_120_);
return v___x_121_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr(lean_object* v_x_146_, lean_object* v_prec_147_){
_start:
{
switch(lean_obj_tag(v_x_146_))
{
case 0:
{
lean_object* v_name_148_; lean_object* v___x_150_; uint8_t v_isShared_151_; uint8_t v_isSharedCheck_168_; 
v_name_148_ = lean_ctor_get(v_x_146_, 0);
v_isSharedCheck_168_ = !lean_is_exclusive(v_x_146_);
if (v_isSharedCheck_168_ == 0)
{
v___x_150_ = v_x_146_;
v_isShared_151_ = v_isSharedCheck_168_;
goto v_resetjp_149_;
}
else
{
lean_inc(v_name_148_);
lean_dec(v_x_146_);
v___x_150_ = lean_box(0);
v_isShared_151_ = v_isSharedCheck_168_;
goto v_resetjp_149_;
}
v_resetjp_149_:
{
lean_object* v___y_153_; lean_object* v___x_164_; uint8_t v___x_165_; 
v___x_164_ = lean_unsigned_to_nat(1024u);
v___x_165_ = lean_nat_dec_le(v___x_164_, v_prec_147_);
if (v___x_165_ == 0)
{
lean_object* v___x_166_; 
v___x_166_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3);
v___y_153_ = v___x_166_;
goto v___jp_152_;
}
else
{
lean_object* v___x_167_; 
v___x_167_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4);
v___y_153_ = v___x_167_;
goto v___jp_152_;
}
v___jp_152_:
{
lean_object* v___x_154_; lean_object* v___x_155_; lean_object* v___x_157_; 
v___x_154_ = ((lean_object*)(lp_FormalLean_FormalLean_instReprPropAst_repr___closed__2));
v___x_155_ = l_Nat_reprFast(v_name_148_);
if (v_isShared_151_ == 0)
{
lean_ctor_set_tag(v___x_150_, 3);
lean_ctor_set(v___x_150_, 0, v___x_155_);
v___x_157_ = v___x_150_;
goto v_reusejp_156_;
}
else
{
lean_object* v_reuseFailAlloc_163_; 
v_reuseFailAlloc_163_ = lean_alloc_ctor(3, 1, 0);
lean_ctor_set(v_reuseFailAlloc_163_, 0, v___x_155_);
v___x_157_ = v_reuseFailAlloc_163_;
goto v_reusejp_156_;
}
v_reusejp_156_:
{
lean_object* v___x_158_; lean_object* v___x_159_; uint8_t v___x_160_; lean_object* v___x_161_; lean_object* v___x_162_; 
v___x_158_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v___x_158_, 0, v___x_154_);
lean_ctor_set(v___x_158_, 1, v___x_157_);
lean_inc(v___y_153_);
v___x_159_ = lean_alloc_ctor(4, 2, 0);
lean_ctor_set(v___x_159_, 0, v___y_153_);
lean_ctor_set(v___x_159_, 1, v___x_158_);
v___x_160_ = 0;
v___x_161_ = lean_alloc_ctor(6, 1, 1);
lean_ctor_set(v___x_161_, 0, v___x_159_);
lean_ctor_set_uint8(v___x_161_, sizeof(void*)*1, v___x_160_);
v___x_162_ = l_Repr_addAppParen(v___x_161_, v_prec_147_);
return v___x_162_;
}
}
}
}
case 1:
{
lean_object* v_p_169_; lean_object* v___x_170_; lean_object* v___y_172_; uint8_t v___x_180_; 
v_p_169_ = lean_ctor_get(v_x_146_, 0);
lean_inc_ref(v_p_169_);
lean_dec_ref_known(v_x_146_, 1);
v___x_170_ = lean_unsigned_to_nat(1024u);
v___x_180_ = lean_nat_dec_le(v___x_170_, v_prec_147_);
if (v___x_180_ == 0)
{
lean_object* v___x_181_; 
v___x_181_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3);
v___y_172_ = v___x_181_;
goto v___jp_171_;
}
else
{
lean_object* v___x_182_; 
v___x_182_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4);
v___y_172_ = v___x_182_;
goto v___jp_171_;
}
v___jp_171_:
{
lean_object* v___x_173_; lean_object* v___x_174_; lean_object* v___x_175_; lean_object* v___x_176_; uint8_t v___x_177_; lean_object* v___x_178_; lean_object* v___x_179_; 
v___x_173_ = ((lean_object*)(lp_FormalLean_FormalLean_instReprPropAst_repr___closed__7));
v___x_174_ = lp_FormalLean_FormalLean_instReprPropAst_repr(v_p_169_, v___x_170_);
v___x_175_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v___x_175_, 0, v___x_173_);
lean_ctor_set(v___x_175_, 1, v___x_174_);
lean_inc(v___y_172_);
v___x_176_ = lean_alloc_ctor(4, 2, 0);
lean_ctor_set(v___x_176_, 0, v___y_172_);
lean_ctor_set(v___x_176_, 1, v___x_175_);
v___x_177_ = 0;
v___x_178_ = lean_alloc_ctor(6, 1, 1);
lean_ctor_set(v___x_178_, 0, v___x_176_);
lean_ctor_set_uint8(v___x_178_, sizeof(void*)*1, v___x_177_);
v___x_179_ = l_Repr_addAppParen(v___x_178_, v_prec_147_);
return v___x_179_;
}
}
case 2:
{
lean_object* v_p_183_; lean_object* v_q_184_; lean_object* v___x_186_; uint8_t v_isShared_187_; uint8_t v_isSharedCheck_207_; 
v_p_183_ = lean_ctor_get(v_x_146_, 0);
v_q_184_ = lean_ctor_get(v_x_146_, 1);
v_isSharedCheck_207_ = !lean_is_exclusive(v_x_146_);
if (v_isSharedCheck_207_ == 0)
{
v___x_186_ = v_x_146_;
v_isShared_187_ = v_isSharedCheck_207_;
goto v_resetjp_185_;
}
else
{
lean_inc(v_q_184_);
lean_inc(v_p_183_);
lean_dec(v_x_146_);
v___x_186_ = lean_box(0);
v_isShared_187_ = v_isSharedCheck_207_;
goto v_resetjp_185_;
}
v_resetjp_185_:
{
lean_object* v___x_188_; lean_object* v___y_190_; uint8_t v___x_204_; 
v___x_188_ = lean_unsigned_to_nat(1024u);
v___x_204_ = lean_nat_dec_le(v___x_188_, v_prec_147_);
if (v___x_204_ == 0)
{
lean_object* v___x_205_; 
v___x_205_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3);
v___y_190_ = v___x_205_;
goto v___jp_189_;
}
else
{
lean_object* v___x_206_; 
v___x_206_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4);
v___y_190_ = v___x_206_;
goto v___jp_189_;
}
v___jp_189_:
{
lean_object* v___x_191_; lean_object* v___x_192_; lean_object* v___x_193_; lean_object* v___x_195_; 
v___x_191_ = lean_box(1);
v___x_192_ = ((lean_object*)(lp_FormalLean_FormalLean_instReprPropAst_repr___closed__10));
v___x_193_ = lp_FormalLean_FormalLean_instReprPropAst_repr(v_p_183_, v___x_188_);
if (v_isShared_187_ == 0)
{
lean_ctor_set_tag(v___x_186_, 5);
lean_ctor_set(v___x_186_, 1, v___x_193_);
lean_ctor_set(v___x_186_, 0, v___x_192_);
v___x_195_ = v___x_186_;
goto v_reusejp_194_;
}
else
{
lean_object* v_reuseFailAlloc_203_; 
v_reuseFailAlloc_203_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v_reuseFailAlloc_203_, 0, v___x_192_);
lean_ctor_set(v_reuseFailAlloc_203_, 1, v___x_193_);
v___x_195_ = v_reuseFailAlloc_203_;
goto v_reusejp_194_;
}
v_reusejp_194_:
{
lean_object* v___x_196_; lean_object* v___x_197_; lean_object* v___x_198_; lean_object* v___x_199_; uint8_t v___x_200_; lean_object* v___x_201_; lean_object* v___x_202_; 
v___x_196_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v___x_196_, 0, v___x_195_);
lean_ctor_set(v___x_196_, 1, v___x_191_);
v___x_197_ = lp_FormalLean_FormalLean_instReprPropAst_repr(v_q_184_, v___x_188_);
v___x_198_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v___x_198_, 0, v___x_196_);
lean_ctor_set(v___x_198_, 1, v___x_197_);
lean_inc(v___y_190_);
v___x_199_ = lean_alloc_ctor(4, 2, 0);
lean_ctor_set(v___x_199_, 0, v___y_190_);
lean_ctor_set(v___x_199_, 1, v___x_198_);
v___x_200_ = 0;
v___x_201_ = lean_alloc_ctor(6, 1, 1);
lean_ctor_set(v___x_201_, 0, v___x_199_);
lean_ctor_set_uint8(v___x_201_, sizeof(void*)*1, v___x_200_);
v___x_202_ = l_Repr_addAppParen(v___x_201_, v_prec_147_);
return v___x_202_;
}
}
}
}
case 3:
{
lean_object* v_p_208_; lean_object* v_q_209_; lean_object* v___x_211_; uint8_t v_isShared_212_; uint8_t v_isSharedCheck_232_; 
v_p_208_ = lean_ctor_get(v_x_146_, 0);
v_q_209_ = lean_ctor_get(v_x_146_, 1);
v_isSharedCheck_232_ = !lean_is_exclusive(v_x_146_);
if (v_isSharedCheck_232_ == 0)
{
v___x_211_ = v_x_146_;
v_isShared_212_ = v_isSharedCheck_232_;
goto v_resetjp_210_;
}
else
{
lean_inc(v_q_209_);
lean_inc(v_p_208_);
lean_dec(v_x_146_);
v___x_211_ = lean_box(0);
v_isShared_212_ = v_isSharedCheck_232_;
goto v_resetjp_210_;
}
v_resetjp_210_:
{
lean_object* v___x_213_; lean_object* v___y_215_; uint8_t v___x_229_; 
v___x_213_ = lean_unsigned_to_nat(1024u);
v___x_229_ = lean_nat_dec_le(v___x_213_, v_prec_147_);
if (v___x_229_ == 0)
{
lean_object* v___x_230_; 
v___x_230_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3);
v___y_215_ = v___x_230_;
goto v___jp_214_;
}
else
{
lean_object* v___x_231_; 
v___x_231_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4);
v___y_215_ = v___x_231_;
goto v___jp_214_;
}
v___jp_214_:
{
lean_object* v___x_216_; lean_object* v___x_217_; lean_object* v___x_218_; lean_object* v___x_220_; 
v___x_216_ = lean_box(1);
v___x_217_ = ((lean_object*)(lp_FormalLean_FormalLean_instReprPropAst_repr___closed__13));
v___x_218_ = lp_FormalLean_FormalLean_instReprPropAst_repr(v_p_208_, v___x_213_);
if (v_isShared_212_ == 0)
{
lean_ctor_set_tag(v___x_211_, 5);
lean_ctor_set(v___x_211_, 1, v___x_218_);
lean_ctor_set(v___x_211_, 0, v___x_217_);
v___x_220_ = v___x_211_;
goto v_reusejp_219_;
}
else
{
lean_object* v_reuseFailAlloc_228_; 
v_reuseFailAlloc_228_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v_reuseFailAlloc_228_, 0, v___x_217_);
lean_ctor_set(v_reuseFailAlloc_228_, 1, v___x_218_);
v___x_220_ = v_reuseFailAlloc_228_;
goto v_reusejp_219_;
}
v_reusejp_219_:
{
lean_object* v___x_221_; lean_object* v___x_222_; lean_object* v___x_223_; lean_object* v___x_224_; uint8_t v___x_225_; lean_object* v___x_226_; lean_object* v___x_227_; 
v___x_221_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v___x_221_, 0, v___x_220_);
lean_ctor_set(v___x_221_, 1, v___x_216_);
v___x_222_ = lp_FormalLean_FormalLean_instReprPropAst_repr(v_q_209_, v___x_213_);
v___x_223_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v___x_223_, 0, v___x_221_);
lean_ctor_set(v___x_223_, 1, v___x_222_);
lean_inc(v___y_215_);
v___x_224_ = lean_alloc_ctor(4, 2, 0);
lean_ctor_set(v___x_224_, 0, v___y_215_);
lean_ctor_set(v___x_224_, 1, v___x_223_);
v___x_225_ = 0;
v___x_226_ = lean_alloc_ctor(6, 1, 1);
lean_ctor_set(v___x_226_, 0, v___x_224_);
lean_ctor_set_uint8(v___x_226_, sizeof(void*)*1, v___x_225_);
v___x_227_ = l_Repr_addAppParen(v___x_226_, v_prec_147_);
return v___x_227_;
}
}
}
}
default: 
{
lean_object* v_p_233_; lean_object* v_q_234_; lean_object* v___x_236_; uint8_t v_isShared_237_; uint8_t v_isSharedCheck_257_; 
v_p_233_ = lean_ctor_get(v_x_146_, 0);
v_q_234_ = lean_ctor_get(v_x_146_, 1);
v_isSharedCheck_257_ = !lean_is_exclusive(v_x_146_);
if (v_isSharedCheck_257_ == 0)
{
v___x_236_ = v_x_146_;
v_isShared_237_ = v_isSharedCheck_257_;
goto v_resetjp_235_;
}
else
{
lean_inc(v_q_234_);
lean_inc(v_p_233_);
lean_dec(v_x_146_);
v___x_236_ = lean_box(0);
v_isShared_237_ = v_isSharedCheck_257_;
goto v_resetjp_235_;
}
v_resetjp_235_:
{
lean_object* v___x_238_; lean_object* v___y_240_; uint8_t v___x_254_; 
v___x_238_ = lean_unsigned_to_nat(1024u);
v___x_254_ = lean_nat_dec_le(v___x_238_, v_prec_147_);
if (v___x_254_ == 0)
{
lean_object* v___x_255_; 
v___x_255_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__3);
v___y_240_ = v___x_255_;
goto v___jp_239_;
}
else
{
lean_object* v___x_256_; 
v___x_256_ = lean_obj_once(&lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4, &lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4_once, _init_lp_FormalLean_FormalLean_instReprPropAst_repr___closed__4);
v___y_240_ = v___x_256_;
goto v___jp_239_;
}
v___jp_239_:
{
lean_object* v___x_241_; lean_object* v___x_242_; lean_object* v___x_243_; lean_object* v___x_245_; 
v___x_241_ = lean_box(1);
v___x_242_ = ((lean_object*)(lp_FormalLean_FormalLean_instReprPropAst_repr___closed__16));
v___x_243_ = lp_FormalLean_FormalLean_instReprPropAst_repr(v_p_233_, v___x_238_);
if (v_isShared_237_ == 0)
{
lean_ctor_set_tag(v___x_236_, 5);
lean_ctor_set(v___x_236_, 1, v___x_243_);
lean_ctor_set(v___x_236_, 0, v___x_242_);
v___x_245_ = v___x_236_;
goto v_reusejp_244_;
}
else
{
lean_object* v_reuseFailAlloc_253_; 
v_reuseFailAlloc_253_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v_reuseFailAlloc_253_, 0, v___x_242_);
lean_ctor_set(v_reuseFailAlloc_253_, 1, v___x_243_);
v___x_245_ = v_reuseFailAlloc_253_;
goto v_reusejp_244_;
}
v_reusejp_244_:
{
lean_object* v___x_246_; lean_object* v___x_247_; lean_object* v___x_248_; lean_object* v___x_249_; uint8_t v___x_250_; lean_object* v___x_251_; lean_object* v___x_252_; 
v___x_246_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v___x_246_, 0, v___x_245_);
lean_ctor_set(v___x_246_, 1, v___x_241_);
v___x_247_ = lp_FormalLean_FormalLean_instReprPropAst_repr(v_q_234_, v___x_238_);
v___x_248_ = lean_alloc_ctor(5, 2, 0);
lean_ctor_set(v___x_248_, 0, v___x_246_);
lean_ctor_set(v___x_248_, 1, v___x_247_);
lean_inc(v___y_240_);
v___x_249_ = lean_alloc_ctor(4, 2, 0);
lean_ctor_set(v___x_249_, 0, v___y_240_);
lean_ctor_set(v___x_249_, 1, v___x_248_);
v___x_250_ = 0;
v___x_251_ = lean_alloc_ctor(6, 1, 1);
lean_ctor_set(v___x_251_, 0, v___x_249_);
lean_ctor_set_uint8(v___x_251_, sizeof(void*)*1, v___x_250_);
v___x_252_ = l_Repr_addAppParen(v___x_251_, v_prec_147_);
return v___x_252_;
}
}
}
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_instReprPropAst_repr___boxed(lean_object* v_x_258_, lean_object* v_prec_259_){
_start:
{
lean_object* v_res_260_; 
v_res_260_ = lp_FormalLean_FormalLean_instReprPropAst_repr(v_x_258_, v_prec_259_);
lean_dec(v_prec_259_);
return v_res_260_;
}
}
LEAN_EXPORT uint8_t lp_FormalLean_FormalLean_evalAst(lean_object* v_env_263_, lean_object* v_x_264_){
_start:
{
uint8_t v___y_266_; 
switch(lean_obj_tag(v_x_264_))
{
case 0:
{
lean_object* v_name_269_; lean_object* v___x_270_; uint8_t v___x_271_; 
v_name_269_ = lean_ctor_get(v_x_264_, 0);
lean_inc(v_name_269_);
lean_dec_ref_known(v_x_264_, 1);
v___x_270_ = lean_apply_1(v_env_263_, v_name_269_);
v___x_271_ = lean_unbox(v___x_270_);
return v___x_271_;
}
case 1:
{
lean_object* v_p_272_; uint8_t v___x_273_; 
v_p_272_ = lean_ctor_get(v_x_264_, 0);
lean_inc_ref(v_p_272_);
lean_dec_ref_known(v_x_264_, 1);
v___x_273_ = lp_FormalLean_FormalLean_evalAst(v_env_263_, v_p_272_);
if (v___x_273_ == 0)
{
uint8_t v___x_274_; 
v___x_274_ = 1;
return v___x_274_;
}
else
{
uint8_t v___x_275_; 
v___x_275_ = 0;
return v___x_275_;
}
}
case 2:
{
lean_object* v_p_276_; lean_object* v_q_277_; uint8_t v___x_278_; 
v_p_276_ = lean_ctor_get(v_x_264_, 0);
lean_inc_ref(v_p_276_);
v_q_277_ = lean_ctor_get(v_x_264_, 1);
lean_inc_ref(v_q_277_);
lean_dec_ref_known(v_x_264_, 2);
lean_inc_ref(v_env_263_);
v___x_278_ = lp_FormalLean_FormalLean_evalAst(v_env_263_, v_p_276_);
if (v___x_278_ == 0)
{
lean_dec_ref(v_q_277_);
lean_dec_ref(v_env_263_);
return v___x_278_;
}
else
{
v_x_264_ = v_q_277_;
goto _start;
}
}
case 3:
{
lean_object* v_p_280_; lean_object* v_q_281_; uint8_t v___x_282_; 
v_p_280_ = lean_ctor_get(v_x_264_, 0);
lean_inc_ref(v_p_280_);
v_q_281_ = lean_ctor_get(v_x_264_, 1);
lean_inc_ref(v_q_281_);
lean_dec_ref_known(v_x_264_, 2);
lean_inc_ref(v_env_263_);
v___x_282_ = lp_FormalLean_FormalLean_evalAst(v_env_263_, v_p_280_);
if (v___x_282_ == 0)
{
v_x_264_ = v_q_281_;
goto _start;
}
else
{
lean_dec_ref(v_q_281_);
lean_dec_ref(v_env_263_);
return v___x_282_;
}
}
default: 
{
lean_object* v_p_284_; lean_object* v_q_285_; uint8_t v___x_286_; uint8_t v___x_287_; 
v_p_284_ = lean_ctor_get(v_x_264_, 0);
lean_inc_ref(v_p_284_);
v_q_285_ = lean_ctor_get(v_x_264_, 1);
lean_inc_ref(v_q_285_);
lean_dec_ref_known(v_x_264_, 2);
lean_inc_ref(v_env_263_);
v___x_286_ = lp_FormalLean_FormalLean_evalAst(v_env_263_, v_p_284_);
v___x_287_ = lp_FormalLean_FormalLean_evalAst(v_env_263_, v_q_285_);
if (v___x_286_ == 0)
{
if (v___x_287_ == 0)
{
return v___x_287_;
}
else
{
v___y_266_ = v___x_286_;
goto v___jp_265_;
}
}
else
{
v___y_266_ = v___x_287_;
goto v___jp_265_;
}
}
}
v___jp_265_:
{
if (v___y_266_ == 0)
{
uint8_t v___x_267_; 
v___x_267_ = 1;
return v___x_267_;
}
else
{
uint8_t v___x_268_; 
v___x_268_ = 0;
return v___x_268_;
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean_FormalLean_evalAst___boxed(lean_object* v_env_288_, lean_object* v_x_289_){
_start:
{
uint8_t v_res_290_; lean_object* v_r_291_; 
v_res_290_ = lp_FormalLean_FormalLean_evalAst(v_env_288_, v_x_289_);
v_r_291_ = lean_box(v_res_290_);
return v_r_291_;
}
}
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_instReprPropAst_repr_match__1_splitter___redArg(lean_object* v_x_292_, lean_object* v_h__1_293_, lean_object* v_h__2_294_, lean_object* v_h__3_295_, lean_object* v_h__4_296_, lean_object* v_h__5_297_){
_start:
{
switch(lean_obj_tag(v_x_292_))
{
case 0:
{
lean_object* v_name_298_; lean_object* v___x_299_; 
lean_dec(v_h__5_297_);
lean_dec(v_h__4_296_);
lean_dec(v_h__3_295_);
lean_dec(v_h__2_294_);
v_name_298_ = lean_ctor_get(v_x_292_, 0);
lean_inc(v_name_298_);
lean_dec_ref_known(v_x_292_, 1);
v___x_299_ = lean_apply_1(v_h__1_293_, v_name_298_);
return v___x_299_;
}
case 1:
{
lean_object* v_p_300_; lean_object* v___x_301_; 
lean_dec(v_h__5_297_);
lean_dec(v_h__4_296_);
lean_dec(v_h__3_295_);
lean_dec(v_h__1_293_);
v_p_300_ = lean_ctor_get(v_x_292_, 0);
lean_inc_ref(v_p_300_);
lean_dec_ref_known(v_x_292_, 1);
v___x_301_ = lean_apply_1(v_h__2_294_, v_p_300_);
return v___x_301_;
}
case 2:
{
lean_object* v_p_302_; lean_object* v_q_303_; lean_object* v___x_304_; 
lean_dec(v_h__5_297_);
lean_dec(v_h__4_296_);
lean_dec(v_h__2_294_);
lean_dec(v_h__1_293_);
v_p_302_ = lean_ctor_get(v_x_292_, 0);
lean_inc_ref(v_p_302_);
v_q_303_ = lean_ctor_get(v_x_292_, 1);
lean_inc_ref(v_q_303_);
lean_dec_ref_known(v_x_292_, 2);
v___x_304_ = lean_apply_2(v_h__3_295_, v_p_302_, v_q_303_);
return v___x_304_;
}
case 3:
{
lean_object* v_p_305_; lean_object* v_q_306_; lean_object* v___x_307_; 
lean_dec(v_h__5_297_);
lean_dec(v_h__3_295_);
lean_dec(v_h__2_294_);
lean_dec(v_h__1_293_);
v_p_305_ = lean_ctor_get(v_x_292_, 0);
lean_inc_ref(v_p_305_);
v_q_306_ = lean_ctor_get(v_x_292_, 1);
lean_inc_ref(v_q_306_);
lean_dec_ref_known(v_x_292_, 2);
v___x_307_ = lean_apply_2(v_h__4_296_, v_p_305_, v_q_306_);
return v___x_307_;
}
default: 
{
lean_object* v_p_308_; lean_object* v_q_309_; lean_object* v___x_310_; 
lean_dec(v_h__4_296_);
lean_dec(v_h__3_295_);
lean_dec(v_h__2_294_);
lean_dec(v_h__1_293_);
v_p_308_ = lean_ctor_get(v_x_292_, 0);
lean_inc_ref(v_p_308_);
v_q_309_ = lean_ctor_get(v_x_292_, 1);
lean_inc_ref(v_q_309_);
lean_dec_ref_known(v_x_292_, 2);
v___x_310_ = lean_apply_2(v_h__5_297_, v_p_308_, v_q_309_);
return v___x_310_;
}
}
}
}
LEAN_EXPORT lean_object* lp_FormalLean___private_FormalLean_0__FormalLean_instReprPropAst_repr_match__1_splitter(lean_object* v_motive_311_, lean_object* v_x_312_, lean_object* v_h__1_313_, lean_object* v_h__2_314_, lean_object* v_h__3_315_, lean_object* v_h__4_316_, lean_object* v_h__5_317_){
_start:
{
switch(lean_obj_tag(v_x_312_))
{
case 0:
{
lean_object* v_name_318_; lean_object* v___x_319_; 
lean_dec(v_h__5_317_);
lean_dec(v_h__4_316_);
lean_dec(v_h__3_315_);
lean_dec(v_h__2_314_);
v_name_318_ = lean_ctor_get(v_x_312_, 0);
lean_inc(v_name_318_);
lean_dec_ref_known(v_x_312_, 1);
v___x_319_ = lean_apply_1(v_h__1_313_, v_name_318_);
return v___x_319_;
}
case 1:
{
lean_object* v_p_320_; lean_object* v___x_321_; 
lean_dec(v_h__5_317_);
lean_dec(v_h__4_316_);
lean_dec(v_h__3_315_);
lean_dec(v_h__1_313_);
v_p_320_ = lean_ctor_get(v_x_312_, 0);
lean_inc_ref(v_p_320_);
lean_dec_ref_known(v_x_312_, 1);
v___x_321_ = lean_apply_1(v_h__2_314_, v_p_320_);
return v___x_321_;
}
case 2:
{
lean_object* v_p_322_; lean_object* v_q_323_; lean_object* v___x_324_; 
lean_dec(v_h__5_317_);
lean_dec(v_h__4_316_);
lean_dec(v_h__2_314_);
lean_dec(v_h__1_313_);
v_p_322_ = lean_ctor_get(v_x_312_, 0);
lean_inc_ref(v_p_322_);
v_q_323_ = lean_ctor_get(v_x_312_, 1);
lean_inc_ref(v_q_323_);
lean_dec_ref_known(v_x_312_, 2);
v___x_324_ = lean_apply_2(v_h__3_315_, v_p_322_, v_q_323_);
return v___x_324_;
}
case 3:
{
lean_object* v_p_325_; lean_object* v_q_326_; lean_object* v___x_327_; 
lean_dec(v_h__5_317_);
lean_dec(v_h__3_315_);
lean_dec(v_h__2_314_);
lean_dec(v_h__1_313_);
v_p_325_ = lean_ctor_get(v_x_312_, 0);
lean_inc_ref(v_p_325_);
v_q_326_ = lean_ctor_get(v_x_312_, 1);
lean_inc_ref(v_q_326_);
lean_dec_ref_known(v_x_312_, 2);
v___x_327_ = lean_apply_2(v_h__4_316_, v_p_325_, v_q_326_);
return v___x_327_;
}
default: 
{
lean_object* v_p_328_; lean_object* v_q_329_; lean_object* v___x_330_; 
lean_dec(v_h__4_316_);
lean_dec(v_h__3_315_);
lean_dec(v_h__2_314_);
lean_dec(v_h__1_313_);
v_p_328_ = lean_ctor_get(v_x_312_, 0);
lean_inc_ref(v_p_328_);
v_q_329_ = lean_ctor_get(v_x_312_, 1);
lean_inc_ref(v_q_329_);
lean_dec_ref_known(v_x_312_, 2);
v___x_330_ = lean_apply_2(v_h__5_317_, v_p_328_, v_q_329_);
return v___x_330_;
}
}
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
