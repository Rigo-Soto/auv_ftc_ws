
// ============================================================================
#ifndef AUV_CONTROL__THRUST_ALLOCATOR_HPP_
#define AUV_CONTROL__THRUST_ALLOCATOR_HPP_

#include <Eigen/Dense>
#include <array>
#include <string>
#include <vector>

#include "auv_control/auv_params.hpp"

namespace auv_control {

class ThrustAllocator {
 public:
  explicit ThrustAllocator(const AllocParams & geom);

  void set_fault_factors(const std::array<double, kNumThrusters> & f);

  ControlVec allocate(const WrenchVec & tau_des,
                      double u_min, double u_max,
                      int * status_out = nullptr) const;


  WrenchVec actual_wrench(const ControlVec & u_cmd) const;

  const Eigen::Matrix<double, 4, 6> & B() const { return B_; }

  std::string last_report() const { return report_; }

 private:
  ControlVec pseudo_inverse(const WrenchVec & tau) const;

  // Active-set QP on box-constrained least squares:
  //   min (1/2) v^T v   s.t.  B v = tau_des,  u_min <= v <= u_max.
  ControlVec solve_qp(const WrenchVec & tau_des,
                      double u_min, double u_max,
                      bool * converged) const;

  AllocParams                                       geom_;
  Eigen::Matrix<double, 4, kNumThrusters>            B_;
  Eigen::Matrix<double, kNumThrusters, kNumThrusters> W_;  
  std::array<double, kNumThrusters>                  fault_;
  mutable std::string                                report_;
};

}  // namespace auv_control

#endif  // AUV_CONTROL__THRUST_ALLOCATOR_HPP_