import os
from ament_index_python.packages import get_package_share_directory
from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument, IncludeLaunchDescription, TimerAction
from launch.launch_description_sources import PythonLaunchDescriptionSource
from launch.substitutions import LaunchConfiguration, PathJoinSubstitution
from launch_ros.substitutions import FindPackageShare

def generate_launch_description():
    # 1) Gazebo world only — spawn happens later via TimerAction
    gazebo_launch = IncludeLaunchDescription(
        PythonLaunchDescriptionSource(PathJoinSubstitution([
            FindPackageShare('auv_gazebo'), 'launch', 'gazebo.launch.py'])),
        launch_arguments={'model': LaunchConfiguration('model')}.items(),
    )

    # 2) Controller at t=1s
    controller_launch = TimerAction(
        period=1.0,
        actions=[IncludeLaunchDescription(
            PythonLaunchDescriptionSource(PathJoinSubstitution([
                FindPackageShare('auv_control'), 'launch', 'controller.launch.py'])),
            launch_arguments={
                'use_sim_time': 'true',
                'model': LaunchConfiguration('model'),
            }.items(),
        )],
    )

    return LaunchDescription([
        DeclareLaunchArgument('use_sim_time', default_value='true'),
        DeclareLaunchArgument('model', default_value='torpedo',
            description='Robot model to spawn: torpedo | rexrov'),
        gazebo_launch,
        controller_launch,
    ])
