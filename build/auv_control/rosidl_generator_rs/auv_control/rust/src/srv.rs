#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};




// Corresponds to auv_control__srv__InjectFault_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct InjectFault_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub thruster_id: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub fault_factor: f64,


    // This member is not documented.
    #[allow(missing_docs)]
    pub fault_type: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub ramp_seconds: f64,

}



impl Default for InjectFault_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::InjectFault_Request::default())
  }
}

impl rosidl_runtime_rs::Message for InjectFault_Request {
  type RmwMsg = super::srv::rmw::InjectFault_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        thruster_id: msg.thruster_id,
        fault_factor: msg.fault_factor,
        fault_type: msg.fault_type.as_str().into(),
        ramp_seconds: msg.ramp_seconds,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      thruster_id: msg.thruster_id,
      fault_factor: msg.fault_factor,
        fault_type: msg.fault_type.as_str().into(),
      ramp_seconds: msg.ramp_seconds,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      thruster_id: msg.thruster_id,
      fault_factor: msg.fault_factor,
      fault_type: msg.fault_type.to_string(),
      ramp_seconds: msg.ramp_seconds,
    }
  }
}


// Corresponds to auv_control__srv__InjectFault_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct InjectFault_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub accepted: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for InjectFault_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::InjectFault_Response::default())
  }
}

impl rosidl_runtime_rs::Message for InjectFault_Response {
  type RmwMsg = super::srv::rmw::InjectFault_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        accepted: msg.accepted,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      accepted: msg.accepted,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      accepted: msg.accepted,
      message: msg.message.to_string(),
    }
  }
}






#[link(name = "auv_control__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__auv_control__srv__InjectFault() -> *const std::ffi::c_void;
}

// Corresponds to auv_control__srv__InjectFault
#[allow(missing_docs, non_camel_case_types)]
pub struct InjectFault;

impl rosidl_runtime_rs::Service for InjectFault {
    type Request = InjectFault_Request;
    type Response = InjectFault_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__auv_control__srv__InjectFault() }
    }
}


