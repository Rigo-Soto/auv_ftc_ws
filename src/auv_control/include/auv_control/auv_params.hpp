#ifndef AUV_CONTROL__AUV_PARAMS_HPP_
#define AUV_CONTROL__AUV_PARAMS_HPP_

#include <Eigen/Dense>

namespace auv_control {

// ---- Shared small-vector types (used by every block) ----------------------
using StateVec   = Eigen::Matrix<double, 5, 1>;   // [u v w q r]
using ControlVec = Eigen::Matrix<double, 6, 1>;   // [T1..T6] 6-thruster X-6 layout
using WrenchVec  = Eigen::Matrix<double, 4, 1>;   // [tau_x tau_z tau_m tau_n] (No Sway)
constexpr int kNumThrusters = 6;

struct VehicleParams {
  double mass            = 25.0;    // kg
  double buoyancy_force  = 25.0 * 9.81 * 1.01;  // slightly positive buoyancy, N
  double gravity         = 9.81;    // m/s^2

  double drag_u = 30.0;
  double drag_v = 60.0;
  double drag_w = 60.0;
  double drag_p = 10.0;
  double drag_q = 20.0;
  double drag_r = 20.0;
  double drag_uu = 15.0;
  double drag_vv = 40.0;
  double drag_ww = 40.0;
  double drag_qq = 5.0;
  double drag_rr = 5.0;

  double thrust_max = 100.0;
  double thrust_min = -100.0;
  double u_scale = 25.0;
};

struct AllocParams {
  double b = 0.30;   // lateral arm of horizontals (yaw moment arm)
  double f = 0.40;   // longitudinal arm of verticals (pitch moment arm)
};

inline Eigen::Matrix<double, 4, 6> build_B(const AllocParams & g) {
  Eigen::Matrix<double, 4, 6> B;
  B.setZero();
  B(0, 0) = 1.0;  B(0, 1) = 1.0;  B(0, 2) = 1.0;  B(0, 3) = 1.0;

  B(1, 4) = 1.0;  B(1, 5) = 1.0;

  B(2, 4) = -g.f;
  B(2, 5) = +g.f;

  B(3, 0) = -g.b;  B(3, 1) = +g.b;  B(3, 2) = -g.b;  B(3, 3) = +g.b;

  return B;
}

}  // namespace auv_control

#endif  // AUV_CONTROL__AUV_PARAMS_HPP_