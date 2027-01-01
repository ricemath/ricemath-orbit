/* Adapters use caller-owned input buffers and the common thread-local result. */
static int body_inputs(XLOPER12 *position, XLOPER12 *velocity, double r[3], double v[3]) {
    return read_range(position, r, 3) && read_range(velocity, v, 3);
}
#define DEFINE_B0(name) \
__declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *r, XLOPER12 *v, double m); \
XLOPER12 *__stdcall xll_##name(XLOPER12 *r, XLOPER12 *v, double m) { \
    double position[3]; double velocity[3]; rm_orbit_vector output = {0}; \
    if (!body_inputs(r, v, position, velocity)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } \
    const int32_t status = rm_orbit_##name(position, velocity, m, &output, NULL); \
    return finish_result(status, &output, sizeof output); \
}
#define TYPE_B0 "QQQB$"
#define DEFINE_B1(name) \
__declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *r, XLOPER12 *v, double m); \
XLOPER12 *__stdcall xll_##name(XLOPER12 *r, XLOPER12 *v, double m) { \
    double position[3]; double velocity[3]; double output = 0; \
    if (!body_inputs(r, v, position, velocity)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } \
    const int32_t status = rm_orbit_##name(position, velocity, m, &output, NULL); \
    return finish_result(status, &output, sizeof output); \
}
#define TYPE_B1 TYPE_B0
#define DEFINE_B2(name) \
__declspec(dllexport) XLOPER12 *__stdcall xll_##name(double m); \
XLOPER12 *__stdcall xll_##name(double m) { \
    rm_orbit_lagrange output = {0}; const int32_t status = rm_orbit_##name(m, &output, NULL); \
    return finish_shaped(status, &output, sizeof output, 5); \
}
#define TYPE_B2 "QB$"
#define DEFINE_B3(name) \
__declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *state, double dt, double mu); \
XLOPER12 *__stdcall xll_##name(XLOPER12 *state, double dt, double mu) { \
    double values[6]; rm_orbit_state input; rm_orbit_matrix6 output = {0}; \
    if (!read_range(state, values, 6)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } \
    memcpy(&input, values, sizeof input); \
    const int32_t status = rm_orbit_##name(&input, dt, mu, &output, NULL); \
    return finish_shaped(status, &output, sizeof output, 6); \
}
#define TYPE_B3 "QQBB$"
static int covariance_inputs(XLOPER12 *state, XLOPER12 *cov, rm_orbit_state *input, rm_orbit_matrix6 *matrix) {
    double values[6];
    if (!read_range(state, values, 6) || !read_range(cov, matrix->m, 36)) { return 0; }
    memcpy(input, values, sizeof *input); return 1;
}
#define DEFINE_B4(name) \
__declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *state, XLOPER12 *cov, double dt, double mu); \
XLOPER12 *__stdcall xll_##name(XLOPER12 *state, XLOPER12 *cov, double dt, double mu) { \
    rm_orbit_state input; rm_orbit_matrix6 matrix; rm_orbit_matrix6 output = {0}; \
    if (!covariance_inputs(state, cov, &input, &matrix)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } \
    const int32_t status = rm_orbit_##name(&input, &matrix, dt, mu, &output, NULL); \
    return finish_shaped(status, &output, sizeof output, 6); \
}
#define TYPE_B4 "QQQBB$"
#define DEFINE_B5(name) \
__declspec(dllexport) XLOPER12 *__stdcall xll_##name(XLOPER12 *state, XLOPER12 *cov, XLOPER12 *noise, double dt, double mu); \
XLOPER12 *__stdcall xll_##name(XLOPER12 *state, XLOPER12 *cov, XLOPER12 *noise, double dt, double mu) { \
    rm_orbit_state input; rm_orbit_matrix6 matrix; rm_orbit_matrix6 process; rm_orbit_matrix6 output = {0}; \
    if (!covariance_inputs(state, cov, &input, &matrix) || !read_range(noise, process.m, 36)) { return finish_result(RM_ORBIT_NULL_POINTER, NULL, 0); } \
    const int32_t status = rm_orbit_##name(&input, &matrix, &process, dt, mu, &output, NULL); \
    return finish_shaped(status, &output, sizeof output, 6); \
}
#define TYPE_B5 "QQQQBB$"
#define DEFINE_B6(name) \
__declspec(dllexport) XLOPER12 *__stdcall xll_##name(void); \
XLOPER12 *__stdcall xll_##name(void) { \
    static _Thread_local XLOPER12 result; static _Thread_local XCHAR buffer[256]; \
    result = string_operand(rm_orbit_##name(), buffer); return &result; \
}
#define TYPE_B6 "Q$"
